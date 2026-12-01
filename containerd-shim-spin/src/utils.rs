use std::{
    env,
    net::{SocketAddr, ToSocketAddrs},
    path::{Path, PathBuf},
};

use anyhow::{anyhow, Context, Result};
use containerd_shim_wasm::sandbox::context::WasmLayer;
use oci_spec::image::MediaType;
use spin_app::locked::LockedApp;
use spin_loader::cache::Cache;
use wasmtime_cli_flags::CommonOptions;

use crate::constants;

// create a cache directory at /.cache
// this is needed for the spin LocalLoader to work
// TODO: spin should provide a more flexible `loader::from_file` that
// does not assume the existence of a cache directory
pub(crate) async fn initialize_cache() -> Result<Cache, anyhow::Error> {
    let cache_dir = PathBuf::from("/.cache");
    let cache = Cache::new(Some(cache_dir.clone()))
        .await
        .context("failed to create cache")?;
    env::set_var("XDG_CACHE_HOME", &cache_dir);
    Ok(cache)
}

pub(crate) async fn handle_archive_layer(
    cache: &Cache,
    bytes: impl AsRef<[u8]>,
    digest: impl AsRef<str>,
) -> Result<()> {
    // spin_oci::client::unpack_archive_layer attempts to create a tempdir via tempfile::tempdir()
    // which will fall back to /tmp if TMPDIR is not set. /tmp is either not found or not accessible
    // in the shim environment, hence setting to current working directory.
    if env::var("TMPDIR").is_err() {
        log::debug!(
            "<<< TMPDIR is not set; setting to current working directory for unpacking archive layer"
        );
        env::set_var("TMPDIR", env::current_dir().unwrap_or(".".into()));
    }

    spin_oci::client::unpack_archive_layer(cache, bytes, digest).await
}

// Returns Some(WasmLayer) if the layer contains wasm, otherwise None
pub(crate) fn is_wasm_content(layer: &WasmLayer) -> Option<WasmLayer> {
    if let MediaType::Other(name) = layer.config.media_type() {
        if name == constants::OCI_LAYER_MEDIA_TYPE_WASM
            || name == constants::OCI_LAYER_MEDIA_TYPE_WASM_WKG
        {
            return Some(layer.clone());
        }
    }
    None
}

pub(crate) fn parse_addr(addr: &str) -> Result<SocketAddr> {
    let addrs: SocketAddr = addr
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| anyhow!("could not parse address: {addr}"))?;
    Ok(addrs)
}

fn wasmtime_config_path() -> PathBuf {
    env::var(constants::SPIN_WASMTIME_CONFIG_PATH_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(constants::DEFAULT_WASMTIME_CONFIG_PATH))
}

pub(crate) fn spin_core_config_from_wasmtime_config() -> Result<spin_core::Config> {
    spin_core_config_from_wasmtime_config_path(wasmtime_config_path())
}

/// Builds a Spin engine config from a Wasmtime config file.
///
/// Only Wasm feature flags are applied. Missing config files return the default
/// Spin config.
pub(crate) fn spin_core_config_from_wasmtime_config_path(
    path: impl AsRef<Path>,
) -> Result<spin_core::Config> {
    let mut config = spin_core::Config::default();
    let path = path.as_ref();
    if !path.try_exists()? {
        return Ok(config);
    }

    // Only apply the wasm feature flags
    CommonOptions::from_file(&path)?
        .enable_wasm_features(config.wasmtime_config())
        .map_err(|err| {
            anyhow!(
                "failed to apply Wasmtime config from {}: {err}",
                path.display()
            )
        })?;
    Ok(config)
}

// For each Spin app variable, checks if a container environment variable with
// the same name exists and duplicates it in the environment with the
// application variable prefix
pub(crate) fn configure_application_variables_from_environment_variables(
    resolved: &LockedApp,
) -> Result<()> {
    resolved
        .variables
        .keys()
        .map(|k| k.as_ref())
        .map(str::to_ascii_uppercase)
        .for_each(|variable| {
            env::var(&variable)
                .map(|val| {
                    let prefixed = format!(
                        "{}_{}",
                        constants::SPIN_APPLICATION_VARIABLE_PREFIX,
                        variable
                    );
                    env::set_var(prefixed, val);
                })
                .ok();
        });
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{env, str::FromStr};

    use oci_spec::image::Digest;

    use super::*;

    #[test]
    fn test_configure_application_variables_from_environment_variables() {
        temp_env::with_vars(
            [
                ("SPIN_VARIABLE_DO_NOT_RESET", Some("val1")),
                ("SHOULD_BE_PREFIXED", Some("val2")),
                ("ignored_if_not_uppercased_env", Some("val3")),
            ],
            || {
                let app_json = r#"
                {
                    "spin_lock_version": 1,
                    "entrypoint": "test",
                    "components": [],
                    "variables": {"should_be_prefixed": { "required": "true"},  "do_not_reset" : { "required": "true"}, "not_set_as_container_env": { "required": "true"}, "ignored_if_not_uppercased_env": { "required": "true"}},
                    "triggers": []
                }"#;
                let locked_app = LockedApp::from_json(app_json.as_bytes()).unwrap();

                configure_application_variables_from_environment_variables(&locked_app).unwrap();
                assert_eq!(env::var("SPIN_VARIABLE_DO_NOT_RESET").unwrap(), "val1");
                assert_eq!(
                    env::var("SPIN_VARIABLE_SHOULD_BE_PREFIXED").unwrap(),
                    "val2"
                );
                assert!(env::var("SPIN_VARIABLE_NOT_SET_AS_CONTAINER_ENV").is_err());
                assert!(env::var("SPIN_VARIABLE_IGNORED_IF_NOT_UPPERCASED_ENV").is_err());
                // Original env vars are still retained but not set in variable provider
                assert!(env::var("SHOULD_BE_PREFIXED").is_ok());
            },
        );
    }

    #[test]
    fn can_parse_spin_address() {
        let parsed = parse_addr(constants::SPIN_ADDR_DEFAULT).unwrap();
        assert_eq!(parsed.clone().port(), 80);
        assert_eq!(parsed.ip().to_string(), "0.0.0.0");
    }

    #[test]
    fn wasmtime_config_applies_wasm_features() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("wasmtime.toml");
        let module = wat::parse_str("(module (memory i64 1))").unwrap();

        for enabled in [false, true] {
            std::fs::write(
                &path,
                format!("[wasm]\nmemory64 = {enabled}\ncomponent-model = true\n"),
            )
            .unwrap();
            let mut config = spin_core_config_from_wasmtime_config_path(&path).unwrap();
            let engine = wasmtime::Engine::new(config.wasmtime_config()).unwrap();
            assert_eq!(
                wasmtime::Module::validate(&engine, &module).is_ok(),
                enabled
            );
        }
    }

    #[test]
    fn wasmtime_config_missing_or_invalid() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("wasmtime.toml");
        assert!(spin_core_config_from_wasmtime_config_path(&path).is_ok());
        std::fs::write(&path, "[wasm]\nmemory64 = 'invalid'").unwrap();
        assert!(spin_core_config_from_wasmtime_config_path(&path).is_err());
    }

    #[test]
    fn is_wasm_content_test() {
        let wasm_content = WasmLayer {
            layer: vec![],
            precompiled: false,
            config: oci_spec::image::Descriptor::new(
                MediaType::Other(constants::OCI_LAYER_MEDIA_TYPE_WASM.to_string()),
                1024,
                Digest::from_str(
                    "sha256:6c3c624b58dbbcd3c0dd82b4c53f04194d1247c6eebdaab7c610cf7d66709b3b",
                )
                .unwrap(),
            ),
        };
        // Should be ignored
        let data_content = WasmLayer {
            layer: vec![],
            precompiled: false,
            config: oci_spec::image::Descriptor::new(
                MediaType::Other(spin_oci::client::DATA_MEDIATYPE.to_string()),
                1024,
                Digest::from_str(
                    "sha256:6c3c624b58dbbcd3c0dd82b4c53f04194d1247c6eebdaab7c610cf7d66709b3b",
                )
                .unwrap(),
            ),
        };
        assert!(is_wasm_content(&wasm_content).is_some());
        assert!(is_wasm_content(&data_content).is_none());
    }
}
