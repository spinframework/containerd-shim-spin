use std::{
    collections::HashSet,
    env,
    hash::Hash,
    path::{Path, PathBuf},
};

use anyhow::{bail, Context, Result};
use containerd_shim_wasm::{
    sandbox::{
        context::{RuntimeContext, WasmLayer},
        Sandbox,
    },
    shim::{version, Compiler, Shim, Version},
};
use futures::future;
use log::info;
use oci_spec::runtime::Spec;
use spin_app::locked::LockedApp;
use spin_factor_outbound_networking::validate_service_chaining_for_components;
use spin_trigger::cli::NoCliArgs;
use spin_trigger_http::HttpTrigger;
use spin_trigger_redis::RedisTrigger;
use trigger_command::CommandTrigger;
use trigger_mqtt::MqttTrigger;
use trigger_sqs::SqsTrigger;

use crate::{
    constants,
    source::Source,
    trigger::{
        self, get_supported_triggers, COMMAND_TRIGGER_TYPE, HTTP_TRIGGER_TYPE, MQTT_TRIGGER_TYPE,
        REDIS_TRIGGER_TYPE, SQS_TRIGGER_TYPE,
    },
    utils::{
        configure_application_variables_from_environment_variables, initialize_cache,
        is_wasm_content, parse_addr, spin_core_config_from_wasmtime_config_path,
    },
};

pub struct SpinShim;
pub struct SpinCompiler(wasmtime::Engine);

#[derive(Default)]
pub struct SpinSandbox;

impl Shim for SpinShim {
    type Sandbox = SpinSandbox;

    fn name() -> &'static str {
        "spin"
    }

    fn version() -> Version {
        version!()
    }

    fn supported_layers_types() -> &'static [&'static str] {
        &[
            constants::OCI_LAYER_MEDIA_TYPE_WASM,
            constants::OCI_LAYER_MEDIA_TYPE_WASM_WKG,
            spin_oci::client::ARCHIVE_MEDIATYPE,
            spin_oci::client::DATA_MEDIATYPE,
            spin_oci::client::SPIN_APPLICATION_MEDIA_TYPE,
        ]
    }

    #[allow(refining_impl_trait)]
    async fn compiler_with_spec(spec: &Spec) -> Option<SpinCompiler> {
        let container_path = wasmtime_config_path_from_spec(spec);
        let host_path =
            mounted_source_path(spec, &container_path).unwrap_or_else(|| container_path.clone());
        let mut config = spin_core_config_from_wasmtime_config_path(host_path)
            .expect("failed to apply Wasmtime config from path");
        Some(SpinCompiler(
            wasmtime::Engine::new(config.wasmtime_config()).unwrap(),
        ))
    }
}

impl Sandbox for SpinSandbox {
    async fn run_wasi(&self, ctx: &impl RuntimeContext) -> Result<i32> {
        // Set the container environment variables which will be collected by Spin's
        // [environment variable provider]. We use these variables to configure both the Spin runtime
        // and the Spin application per the [SKIP 003] proposal.
        //
        // TODO: This is a temporary solution to allow Spin to collect the container environment variables.
        // We should later look into other variable providers to collect container variables.
        //
        // [SKIP 003]: https://github.com/spinkube/skips/tree/main/proposals/003-shim-runtime-options
        // [environment variable provider]: https://github.com/fermyon/spin/blob/v3.0.0/crates/variables/src/env.rs
        ctx.envs().iter().for_each(|v| {
            let (key, value) = v.split_once('=').unwrap_or((v.as_str(), ""));
            env::set_var(key, value);
        });

        info!("setting up wasi");

        let (abortable, abort_handle) = futures::future::abortable(self.wasm_exec_async(ctx));
        ctrlc::set_handler(move || abort_handle.abort())?;

        match abortable.await {
            Ok(Ok(())) => {
                info!("run_wasi shut down: exiting");
                Ok(0)
            }
            Ok(Err(err)) => {
                log::error!("run_wasi ERROR >>>  failed: {err:?}");
                Err(err)
            }
            Err(aborted) => {
                info!("Received signal to abort: {aborted:?}");
                Ok(0)
            }
        }
    }

    async fn can_handle(&self, _ctx: &impl RuntimeContext) -> Result<()> {
        Ok(())
    }
}

/// Returns true only when every wasm layer in `ctx` originates from the shim's
/// local containerd precompile cache (indicated by `WasmLayer::precompiled == true`).
/// AOT component loading must only be enabled when this is the case; otherwise
/// attacker-supplied precompiled bytes from OCI image layers could be deserialized
/// unsafely.
fn layers_from_precompile_cache(ctx: &impl RuntimeContext) -> bool {
    match ctx.entrypoint().source {
        containerd_shim_wasm::sandbox::context::Source::Oci(layers) => {
            let wasm_layers: Vec<_> = layers
                .iter()
                .filter(|l| is_wasm_content(l).is_some())
                .collect();
            !wasm_layers.is_empty() && wasm_layers.iter().all(|l| l.precompiled)
        }
        _ => false,
    }
}

impl SpinSandbox {
    async fn wasm_exec_async(&self, ctx: &impl RuntimeContext) -> Result<()> {
        let cache = initialize_cache().await?;
        let app_source = Source::from_ctx(ctx, &cache).await?;
        let mut locked_app = app_source.to_locked_app(&cache).await?;
        if let Ok(components_env) = env::var(constants::SPIN_COMPONENTS_TO_RETAIN_ENV) {
            let components = components_env
                .split(',')
                .filter(|s| !s.is_empty())
                .collect::<Vec<&str>>();
            locked_app = spin_app::retain_components(
                locked_app,
                &components,
                &[&validate_service_chaining_for_components],
            )
            .with_context(|| {
                format!(
                    "failed to resolve application with only [{components:?}] components retained by configured environment variable {}", constants::SPIN_COMPONENTS_TO_RETAIN_ENV
                )
            })?;
        }
        configure_application_variables_from_environment_variables(&locked_app)?;
        let trigger_cmds = get_supported_triggers(&locked_app)
            .with_context(|| format!("Couldn't find trigger executor for {app_source:?}"))?;
        spin_telemetry::init(
            version!().version.to_string(),
            spin_connection_semaphore::metric_histogram_buckets(),
        )?;

        self.run_trigger(ctx, &trigger_cmds, locked_app, app_source)
            .await
    }

    async fn run_trigger(
        &self,
        ctx: &impl RuntimeContext,
        trigger_types: &HashSet<String>,
        app: LockedApp,
        app_source: Source,
    ) -> Result<()> {
        let mut loader = spin_trigger::loader::ComponentLoader::default();
        match app_source {
            Source::OciSpin | Source::OciWkg(_) => {
                // Enable AOT only when every wasm layer originated from the shim's
                // containerd precompile cache. If any layer came directly from an OCI
                // image (precompiled: false), AOT loading is skipped so we never call
                // unsafe deserialization on attacker-controlled bytes.
                if layers_from_precompile_cache(ctx) {
                    unsafe {
                        loader.enable_loading_aot_compiled_components();
                    }
                }
            }
            Source::File(_) => {}
        };
        // Box::leak gives a 'static reference. The loader lives for the process lifetime,
        // which is fine since this function runs once per container invocation.
        let loader: &'static _ = Box::leak(Box::new(loader));

        let mut futures_list = Vec::new();
        let mut trigger_type_map = Vec::new();
        // The `HOSTNAME` environment variable should contain the fully unique container name
        let app_id = std::sync::Arc::<str>::from(
            std::env::var("HOSTNAME").unwrap_or_else(|_| "unknown".into()),
        );
        for trigger_type in trigger_types.iter() {
            let app = spin_app::App::new(app_id.clone(), app.clone());
            let f = match trigger_type.as_str() {
                HTTP_TRIGGER_TYPE => {
                    let address_str = env::var(constants::SPIN_HTTP_LISTEN_ADDR_ENV)
                        .unwrap_or_else(|_| constants::SPIN_ADDR_DEFAULT.to_string());
                    let address = parse_addr(&address_str)?;
                    let cli_args = spin_trigger_http::CliArgs {
                        address,
                        tls_cert: None,
                        tls_key: None,
                        find_free_port: false,
                        http1_max_buf_size: None,
                        max_instance_reuse_count: None,
                        max_instance_concurrent_reuse_count: None,
                        request_timeout: None,
                        idle_instance_timeout: spin_trigger_http::Range::Value(
                            std::time::Duration::from_secs(1),
                        ),
                        format: spin_trigger_http::OutputFormat::default(),
                    };
                    trigger::run::<HttpTrigger>(cli_args, app, loader).await?
                }
                REDIS_TRIGGER_TYPE => trigger::run::<RedisTrigger>(NoCliArgs, app, loader).await?,
                SQS_TRIGGER_TYPE => trigger::run::<SqsTrigger>(NoCliArgs, app, loader).await?,
                COMMAND_TRIGGER_TYPE => {
                    let cli_args = trigger_command::CliArgs {
                        guest_args: ctx.args().to_vec(),
                    };
                    trigger::run::<CommandTrigger>(cli_args, app, loader).await?
                }
                MQTT_TRIGGER_TYPE => {
                    let cli_args = trigger_mqtt::CliArgs { test: false };
                    trigger::run::<MqttTrigger>(cli_args, app, loader).await?
                }
                _ => {
                    // This should never happen as we check for supported triggers in get_supported_triggers
                    unreachable!()
                }
            };

            trigger_type_map.push(trigger_type.clone());
            futures_list.push(f);
        }

        info!(" >>> notifying main thread we are about to start");

        // exit as soon as any of the trigger completes/exits
        let (result, index, rest) = future::select_all(futures_list).await;
        let trigger_type = &trigger_type_map[index];

        info!(" >>> trigger type '{trigger_type}' exited");

        drop(rest);

        result
    }
}

impl Compiler for SpinCompiler {
    fn cache_key(&self) -> impl Hash {
        self.0.precompile_compatibility_hash()
    }

    async fn compile(&self, layers: &[WasmLayer]) -> Result<Vec<Option<Vec<u8>>>> {
        // Runwasi expects layers to be returned in the same order, so wrap each layer in an option, setting non Wasm layers to None
        let precompiled_layers = layers
            .iter()
            .map(|layer| match is_wasm_content(layer) {
                Some(wasm_layer) => {
                    log::info!(
                        "Precompile called for wasm layer {:?}",
                        wasm_layer.config.digest()
                    );
                    if wasm_layer.precompiled {
                        // Layer came from the local containerd precompile cache — only
                        // accept it if Wasmtime confirms the bytes are a valid artifact.
                        if wasmtime::Engine::detect_precompiled(&wasm_layer.layer).is_some() {
                            log::info!(
                                "Layer already precompiled {:?}",
                                wasm_layer.config.digest()
                            );
                            Ok(None)
                        } else {
                            bail!(
                                "Layer is marked as precompiled but does not appear to be a valid precompiled component"
                            )
                        }
                    } else {
                        // Layer came from an OCI image layer — always recompile from
                        // WASM bytes, never trust precompiled-looking content from
                        // untrusted image layers.
                        let component =
                            spin_componentize::componentize_if_necessary(&wasm_layer.layer)?;
                        let precompiled = self.0.precompile_component(&component)?;
                        Ok(Some(precompiled))
                    }
                }
                None => Ok(None),
            })
            .collect::<anyhow::Result<_>>()?;
        Ok(precompiled_layers)
    }
}

/// Returns the container-visible Wasmtime config path from the OCI spec.
///
/// The path comes from `SPIN_WASMTIME_CONFIG_PATH` in the container process
/// environment, or falls back to `/runtime/wasmtime.toml`.
fn wasmtime_config_path_from_spec(spec: &Spec) -> PathBuf {
    spec.process()
        .as_ref()
        .and_then(|process| process.env().as_ref())
        .and_then(|envs| {
            envs.iter().find_map(|env| {
                env.split_once('=')
                    .filter(|(key, _)| *key == constants::SPIN_WASMTIME_CONFIG_PATH_ENV)
                    .map(|(_, value)| PathBuf::from(value))
            })
        })
        .unwrap_or_else(|| PathBuf::from(constants::DEFAULT_WASMTIME_CONFIG_PATH))
}

/// Resolves an exact file mount from container path to host path.
fn mounted_source_path(spec: &Spec, container_path: &Path) -> Option<PathBuf> {
    spec.mounts().as_ref()?.iter().find_map(|mount| {
        let source = mount.source().as_ref()?;
        let destination = mount.destination();

        if container_path == destination {
            return Some(source.clone());
        }

        None
    })
}

#[cfg(test)]
mod tests {
    use std::str::FromStr as _;

    use oci_spec::{
        image::{Digest, MediaType},
        runtime::Spec,
    };

    use super::*;

    #[test]
    fn resolves_wasmtime_config_from_exact_file_mount() {
        let spec: Spec = serde_json::from_str(&format!(
            r#"{{
                "ociVersion": "1.0.2",
                "process": {{
                    "user": {{}},
                    "cwd": "/",
                    "env": ["{}=/runtime/wasmtime.toml"]
                }},
                "mounts": [
                    {{
                        "destination": "/runtime/wasmtime.toml",
                        "type": "bind",
                        "source": "/var/lib/kubelet/pods/pod/volume-subpaths/wasmtime-config/container/0"
                    }}
                ]
            }}"#,
            constants::SPIN_WASMTIME_CONFIG_PATH_ENV
        ))
        .unwrap();

        assert_eq!(
            wasmtime_config_path_from_spec(&spec),
            PathBuf::from("/runtime/wasmtime.toml")
        );
        assert_eq!(
            mounted_source_path(&spec, Path::new("/runtime/wasmtime.toml")),
            Some(PathBuf::from(
                "/var/lib/kubelet/pods/pod/volume-subpaths/wasmtime-config/container/0"
            ))
        );
    }

    #[tokio::test]
    async fn precompile() {
        let module = wat::parse_str("(module)").unwrap();
        let wasmtime_engine = wasmtime::Engine::default();
        let component = wasmtime::component::Component::new(&wasmtime_engine, "(component)")
            .unwrap()
            .serialize()
            .unwrap();
        let wasm_layers: Vec<WasmLayer> = vec![
            // Wasm module from OCI — needs compilation
            WasmLayer {
                layer: module.clone(),
                precompiled: false,
                config: oci_spec::image::Descriptor::new(
                    MediaType::Other(constants::OCI_LAYER_MEDIA_TYPE_WASM.to_string()),
                    1024,
                    Digest::from_str(
                        "sha256:6c3c624b58dbbcd3c0dd82b4c53f04194d1247c6eebdaab7c610cf7d66709b3b",
                    )
                    .unwrap(),
                ),
            },
            // Already-compiled layer from the containerd precompile cache
            WasmLayer {
                layer: component.to_owned(),
                precompiled: true,
                config: oci_spec::image::Descriptor::new(
                    MediaType::Other(constants::OCI_LAYER_MEDIA_TYPE_WASM.to_string()),
                    1024,
                    Digest::from_str(
                        "sha256:6c3c624b58dbbcd3c0dd82b4c53f04194d1247c6eebdaab7c610cf7d66709b3b",
                    )
                    .unwrap(),
                ),
            },
            // Non-wasm data layer — should be skipped
            WasmLayer {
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
            },
        ];
        let compiler = SpinCompiler(wasmtime_engine);
        let precompiled = compiler
            .compile(&wasm_layers)
            .await
            .expect("compile failed");
        assert_eq!(precompiled.len(), 3);
        assert_ne!(precompiled[0].as_deref().expect("no first entry"), module);
        // Cache layer: returned as None so the framework uses the already-compiled bytes
        assert_eq!(precompiled[1], None);
        assert!(precompiled[2].is_none());
    }

    /// An OCI image layer containing valid precompiled
    /// (native) bytes must be rejected rather than passed through to the AOT
    /// loader. The `precompiled: false` flag signals "this came from an OCI
    /// image, not from the trusted local cache."
    #[tokio::test]
    async fn precompile_rejects_oci_layer_with_precompiled_bytes() {
        let wasmtime_engine = wasmtime::Engine::default();
        // Produce real precompiled bytes using the same engine config
        let compiled_bytes = wasmtime::component::Component::new(&wasmtime_engine, "(component)")
            .unwrap()
            .serialize()
            .unwrap();

        // Sanity-check: confirm these bytes actually look precompiled
        assert!(wasmtime::Engine::detect_precompiled(&compiled_bytes).is_some());

        // Simulate an OCI image whose wasm layer already contains precompiled bytes
        let oci_layer = WasmLayer {
            layer: compiled_bytes,
            precompiled: false, // from OCI, not from cache
            config: oci_spec::image::Descriptor::new(
                MediaType::Other(constants::OCI_LAYER_MEDIA_TYPE_WASM.to_string()),
                1024,
                Digest::from_str(
                    "sha256:6c3c624b58dbbcd3c0dd82b4c53f04194d1247c6eebdaab7c610cf7d66709b3b",
                )
                .unwrap(),
            ),
        };

        let compiler = SpinCompiler(wasmtime_engine);
        let result = compiler.compile(&[oci_layer]).await;

        assert!(
            result.is_err(),
            "OCI layer with precompiled bytes must not be trusted"
        );
    }
}
