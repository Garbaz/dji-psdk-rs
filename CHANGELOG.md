# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `serde` feature in `dji-psdk` and `dji-psdk-telemetry`: `Serialize` and `Deserialize` for
  `AppInfo`, `FirmwareVersion`, `Version`, `UsbId`, `UsbBulkChannelInfo`, `UsbBulkDeviceInfo`,
  `FfsChannel` and `Frequency`.

## [0.1.0] - 2026-12-10

Initial release of `dji-psdk-sys`, `dji-psdk` and `dji-psdk-telemetry`.

[Unreleased]: https://github.com/Garbaz/dji-psdk-rs/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Garbaz/dji-psdk-rs/releases/tag/v0.1.0
