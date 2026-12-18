# Changelog

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed
- TODO

## [v0.29.0] - 2026-12-17

### Added
- Automatically open a PR updating the SpinKube docs on each release ([#490](https://github.com/spinframework/containerd-shim-spin/pull/490))
- Document the Spin to shim release version map ([#489](https://github.com/spinframework/containerd-shim-spin/pull/489))

### Changed
- Bump dependencies, update to Spin v4.4.0 ([#500](https://github.com/spinframework/containerd-shim-spin/pull/500))
- Bump dependencies, update to Spin v4.3.1 ([#498](https://github.com/spinframework/containerd-shim-spin/pull/498))
- Update WIT for newer Rust toolchain ([#497](https://github.com/spinframework/containerd-shim-spin/pull/497))
- Make integration tests easier to run locally ([#499](https://github.com/spinframework/containerd-shim-spin/pull/499))
- Update Rust dependencies and GitHub Actions ([#496](https://github.com/spinframework/containerd-shim-spin/pull/496), [#494](https://github.com/spinframework/containerd-shim-spin/pull/494), [#493](https://github.com/spinframework/containerd-shim-spin/pull/493), [#491](https://github.com/spinframework/containerd-shim-spin/pull/491))

### Fixed
- Initialize Spin's TLS crypto provider ([#498](https://github.com/spinframework/containerd-shim-spin/pull/498))

## [v0.28.0] - 2026-12-01
- Bump WIT package version to current version ([#486](https://github.com/spinframework/containerd-shim-spin/pull/486))
- Publish a target environment for the containerd-shim-spin- #453
([#453](https://github.com/spinframework/containerd-shim-spin/pull/453))
- Bump dependencies, update to Spin v4.3.0, and pin Traefik version in tests ([#484](https://github.com/spinframework/containerd-shim-spin/pull/484))

## [v0.27.2] - 2026-11-02

### Changed
- Update to Spin v4.2.6 dependencies ([#468](https://github.com/spinframework/containerd-shim-spin/pull/468))
- Update Rust dependencies ([#468](https://github.com/spinframework/containerd-shim-spin/pull/468))
- Update sample apps to latest Spin SDK and runtime versions ([#463](https://github.com/spinframework/containerd-shim-spin/pull/463))

## [v0.27.1] - 2026-10-29

### Changed
- Update Rust dependencies ([#465](https://github.com/spinframework/containerd-shim-spin/pull/465))
- Update the integration test Spin CLI to v4.2.5 ([#460](https://github.com/spinframework/containerd-shim-spin/pull/460))
- Update end-to-end CI to use the latest Kubernetes version ([#462](https://github.com/spinframework/containerd-shim-spin/pull/462))
- Expand the contributing documentation ([#464](https://github.com/spinframework/containerd-shim-spin/pull/464))

## [v0.27.0] - 2026-10-28

### Changed
- Update to Spin v4.2.5 dependencies and Rust 1.97 ([#455](https://github.com/spinframework/containerd-shim-spin/pull/455))
- Pin the cross-compilation base image for reliable builds ([#455](https://github.com/spinframework/containerd-shim-spin/pull/455))
- Update the Go test component build to TinyGo 0.41.1 and Go 1.26, and include it in integration tests ([#455](https://github.com/spinframework/containerd-shim-spin/pull/455))

## [v0.26.0] - 2026-09-18

### Changed
- Update to Spin v4.1.0 dependencies and compatible trigger plugins ([#450](https://github.com/spinframework/containerd-shim-spin/pull/450))
- Increase the compiler recursion limit ([#450](https://github.com/spinframework/containerd-shim-spin/pull/450))

## [v0.25.1] - 2026-06-12
### Fixed
- bump to containerd-shim-wasm v1.0.1 for security improvements ([#447](https://github.com/spinframework/containerd-shim-spin/pull/447))

## [v0.25.0] - 2026-06-11

### Changed
- arm64 compilation for developer ([#425](https://github.com/spinframework/containerd-shim-spin/pull/425))
- Create Runtime Class Manager Shim resources in releases ([#443](https://github.com/spinframework/containerd-shim-spin/pull/443))
- use Kind instead of k3d for tests and released image ([#441](https://github.com/spinframework/containerd-shim-spin/pull/441))
- Bump to Spin 4.0.1 dependencies and triggers ([#437](https://github.com/spinframework/containerd-shim-spin/pull/437))

## [v0.24.0] - 2026-04-10

### Changed
- Advertise that node-installer is being deprecated in favor of runtime class manager ([#388](https://github.com/spinframework/containerd-shim-spin/pull/388))
- Use Wasmtime configuration defaults from `spin_core` crate ([#423](https://github.com/spinframework/containerd-shim-spin/pull/423))
- Dependencies updates ([#403](https://github.com/spinframework/containerd-shim-spin/pull/403), [#404](https://github.com/spinframework/containerd-shim-spin/pull/404), [#406](https://github.com/spinframework/containerd-shim-spin/pull/406), [#407](https://github.com/spinframework/containerd-shim-spin/pull/407))
- Bump to Spin 3.6.3 release for Wasmtime security updates ([#427](https://github.com/spinframework/containerd-shim-spin/pull/427))

### Fixed
- Update traefik API group and remove strip-prefix middleware ([#417](https://github.com/spinframework/containerd-shim-spin/pull/417))
- Update K3d k3s image to Kubernetes 1.35.2 ([#415](https://github.com/spinframework/containerd-shim-spin/pull/415))
- Update Cross image to build libseccomp from source, drop jorgeprendes420 images ([#428](https://github.com/spinframework/containerd-shim-spin/pull/428))

## [v0.23.0] - 2026-02-25

### Added
- Add integration test for directly running the shim with docker ([#377](https://github.com/spinframework/containerd-shim-spin/pull/377))

### Changed
- Update to use Spin v3.6.2 dependencies ([#397](https://github.com/spinframework/containerd-shim-spin/pull/397))
- Update to use Spin v3.6.1 dependencies and support packages pushed with `wkg` ([#392](https://github.com/spinframework/containerd-shim-spin/pull/392))
- Dependency updates ([#372](https://github.com/spinframework/containerd-shim-spin/pull/372), [#373](https://github.com/spinframework/containerd-shim-spin/pull/373), [#375](https://github.com/spinframework/containerd-shim-spin/pull/375), [#393](https://github.com/spinframework/containerd-shim-spin/pull/393))

### Fixed
- Fix node-installer logic for k3s and rke2 ([#389](https://github.com/spinframework/containerd-shim-spin/pull/389))
- Fix broken spin dotnet container build ([#391](https://github.com/spinframework/containerd-shim-spin/pull/391))

## [v0.22.0] - 2025-10-31

### Changed
- Update to use Spin v3.5.0 dependencies ([#369](https://github.com/spinframework/containerd-shim-spin/pull/369))
- Dependencies updates ([#364](https://github.com/spinframework/containerd-shim-spin/pull/364), [#365](https://github.com/spinframework/containerd-shim-spin/pull/365), [#366](https://github.com/spinframework/containerd-shim-spin/pull/366), [#367](https://github.com/spinframework/containerd-shim-spin/pull/367))

## [v0.21.0] - 2025-08-27

### Changed
- Update to use Spin v3.4.0 dependencies ([#355](https://github.com/spinframework/containerd-shim-spin/pull/355))
- Add script to easily update project version before releases ([#200](https://github.com/spinframework/containerd-shim-spin/pull/200))

## [v0.20.0] - 2025-06-25

### Changed

- Configure trigger builder args to set SPIN_MAX_INSTANCE_MEMORY ([#333](https://github.com/spinframework/containerd-shim-spin/pull/333))
- Update to use Spin v3.3.1 dependencies ([#331](https://github.com/spinframework/containerd-shim-spin/pull/331))
- Bump containerd-shim-wasm to v1.0.0 ([#314](https://github.com/spinframework/containerd-shim-spin/pull/314))
- Add project security policy ([#310](https://github.com/spinframework/containerd-shim-spin/pull/310))


## [v0.19.0] - 2025-03-28

### Changed

- Bump Spin dependencies to v3.2.0 ([#302](https://github.com/spinkube/containerd-shim-spin/pull/302))
- Bump containerd-shim-wasm to v1.0.0-rc.1 ([#299](https://github.com/spinkube/containerd-shim-spin/pull/299))
- Update `node-installer` to work with K3s which already configures the Spin shim ([#301](https://github.com/spinframework/containerd-shim-spin/pull/301))
- In `node-installer`, add SystemCgroup option to containerd runtime options for most K8s distributions ([#289](https://github.com/spinframework/containerd-shim-spin/pull/289))

## [v0.18.0] - 2025-01-14

### Changed

- Use component filtering utils from Spin crate, removing redundant `retain` module ([#213](https://github.com/spinkube/containerd-shim-spin/pull/213))
- Bump Spin dependencies to v3.1.2 ([#263](https://github.com/spinkube/containerd-shim-spin/pull/263))
- Updated the minimum required Rust version to 1.81

## [v0.17.0] - 2024-11-08

### Added

- Added component filtering based on env var `SPIN_COMPONENTS_TO_RETAIN` ([#197](https://github.com/spinkube/containerd-shim-spin/pull/197))
- Improved error hanlding in selective deployment ([#229](https://github.com/spinkube/containerd-shim-spin/pull/229))

### Changed

- Turn off native unwinding from Wasmtime Config to avoid faulty libunwind detection errors ([#215](https://github.com/spinkube/containerd-shim-spin/pull/215))
- Updated the spin version to v3.0.0 ([#230](https://github.com/spinkube/containerd-shim-spin/pull/230))

### Fixed

- FIxed CI errors due to old versions of Go and TinyGo and disk pressure ([#217](https://github.com/spinkube/containerd-shim-spin/pull/217))


## [v0.16.0] - 2024-10-04

### Added

- Added MQTT trigger and tests ([#175](https://github.com/spinkube/containerd-shim-spin/pull/175))
- Make container environment variables accessible as application variables ([#149](https://github.com/spinkube/containerd-shim-spin/pull/149))
- Added feature to conditionally restart the k0s controller service when present during node installation. ([#167](https://github.com/spinkube/containerd-shim-spin/pull/167))

### Changed

- Updated the minimum required Rust version to 1.79 ([#191](https://github.com/spinkube/containerd-shim-spin/pull/191))
- Refactored the shim code by splitting it into different modules ([#185](https://github.com/spinkube/containerd-shim-spin/pull/185))
- Refactored the Makefile to improve its structure and comments([#171](https://github.com/spinkube/containerd-shim-spin/pull/171))
- Merged two Redis trigger test apps into one ([#176](https://github.com/spinkube/containerd-shim-spin/pull/176))
- Simplified the run command in the documentation ([#184](https://github.com/spinkube/containerd-shim-spin/pull/184))
-  Modified Dependabot settings to group patch-level dependency updates ([#162](https://github.com/spinkube/containerd-shim-spin/pull/162))

### Fixed

- Correct currently supported triggers ([#182](https://github.com/spinkube/containerd-shim-spin/pull/182))
- Fixed an error in `setup-linux.sh` script ([#184](https://github.com/spinkube/containerd-shim-spin/pull/184))
- Updated outdated links to `spinkube.dev` ([#170](https://github.com/spinkube/containerd-shim-spin/pull/170))

---

[Unreleased]: <https://github.com/spinframework/containerd-shim-spin/compare/v0.29.0...HEAD>
[v0.29.0]: <https://github.com/spinframework/containerd-shim-spin/compare/v0.28.0...v0.29.0>
[v0.27.1]: <https://github.com/spinframework/containerd-shim-spin/compare/v0.27.0...v0.27.1>
[v0.27.0]: <https://github.com/spinframework/containerd-shim-spin/compare/v0.26.0...v0.27.0>
[v0.26.0]: <https://github.com/spinframework/containerd-shim-spin/compare/v0.25.1...v0.26.0>
[v0.23.0]: <https://github.com/spinframework/containerd-shim-spin/compare/v0.22.0...v0.23.0>
[v0.22.0]: <https://github.com/spinkube/containerd-shim-spin/compare/v0.21.0...v0.22.0>
[v0.21.0]: <https://github.com/spinkube/containerd-shim-spin/compare/v0.20.0...v0.21.0>
[v0.20.0]: <https://github.com/spinkube/containerd-shim-spin/compare/v0.19.0...v0.20.0>
[v0.19.0]: <https://github.com/spinkube/containerd-shim-spin/compare/v0.18.0...v0.19.0>
[v0.18.0]: <https://github.com/spinkube/containerd-shim-spin/compare/v0.17.0...v0.18.0>
[v0.17.0]: https://github.com/spinkube/containerd-shim-spin/compare/v0.16.0...v0.17.0
[v0.16.0]: https://github.com/spinkube/containerd-shim-spin/compare/v0.15.1...v0.16.0
