# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `dji-psdk-sys`: raw bindings for PSDK 3.9.2, 3.13.1, 3.14.1 and 3.18.0 on Linux
  x86_64, aarch64 and 32-bit ARM. The SDK is taken from `PSDK_ROOT` or downloaded with
  the `download` feature; bindings can be regenerated with the `bindgen` feature.
- `dji-psdk`: `Error`/`Result` for PSDK return codes, `SDK_VERSION`, and `psdk_*` cfgs
  for version-gated APIs.
- `dji-psdk`: `platform` module: registers the OS and hardware functions PSDK needs.
  OSAL, file system and sockets are built in (the OSAL and sockets in C, so that PSDK can
  cancel its threads soundly). UART, USB bulk, network and I2C are traits; `platform::linux`
  has default implementations of UART and USB bulk (device mode) for Linux devices.
