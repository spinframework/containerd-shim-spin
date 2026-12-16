# Contributing

Thank you for your interest in contributing to Containerd Shim Spin!

For general guidance, see the [SpinKube contribution documentation](https://www.spinkube.dev/docs/contrib/).

## Commit signatures

All commits must be signed and show as **Verified** on GitHub. See GitHub's guide to [signing commits](https://docs.github.com/en/authentication/managing-commit-signature-verification/signing-commits) for instructions on setting up and using a signing method.

## Development environment

The following commands install cross, run unit tests, and cross-compile the shim:

```sh
make install-cross
make unit-tests
make build
```

## Running e2e tests locally

Install Docker with Buildx, Kind, kubectl, Helm, Spin, Rust and Cargo, Go, and
`wkg` (`make install-wkg`), along with the Rust `wasm32-wasip1` and
`wasm32-wasip2` targets. The tests require network access, including to
`ttl.sh` for the wkg test.

Build the Linux shim and run the suites in a new Kind cluster:

```sh
make build
make integration-tests
```

For an ARM64 host, build and test with:

```sh
make build ARCH=aarch64
make integration-tests ARCH=aarch64
```

Set `BIN_DIR` to use an existing binary directory instead of the default
`target/<target>/release`. The binary must be built for the chosen `ARCH`;
musl builds avoid incompatibilities with the Kind node's glibc.

The tests create `test-cluster` and `test-registry` and use ports 8082 and
5000. Once preparation succeeds, individual suites can be rerun against that
cluster and its existing images:

```sh
make integration-docker-build-push-tests
make integration-spin-registry-push-tests
make integration-wkg-oci-push-tests
```

These targets use the current kubectl context; select `kind-test-cluster` before
running them. A rebuilt shim requires recreating the cluster. When safe,
`make tests/clean` removes the test cluster, registry, staged binary, and
`test/` directory. Local runs skip `free-disk`; CI still runs it.

## Getting help

If you need help contributing, reach out in the `#spinkube-dev` channel on [the SpinKube Slack](https://cloud-native.slack.com/archives/C06PC7JA1EE).
