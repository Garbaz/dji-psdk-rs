# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2] - 2026-12-19

### Added

- `ReturnCode::description` and `ReturnCode::suggestion` in `dji-psdk`: DJI's text for a PSDK
  error code.
- `DJI_ERROR_OBJECTS` in `dji-psdk-sys`: DJI's table of error messages from `dji_error.h`,
  generated with the bindings. The `bindgen` feature now also needs a C compiler.

### Changed

- `Display` of `ReturnCode` shows DJI's description after the code, as in
  `PSDK error 0x100: Parameters are not found.`. Codes without one are shown as before.
- The docs of `AppInfo::baud_rate` no longer say it is the rate of the serial link.
  `Uart::open` receives the rate to open the port at, which may differ.

### Fixed

- A UART or USB bulk write that transferred nothing was reported to PSDK as success with 0
  bytes, and the data was lost without a trace. It is now an error to PSDK and is logged, as
  in DJI's sample UART HAL. A write that returns `Ok(0)` is an error too. Interrupted writes
  are retried.
- `LinuxUart` still refuses writes while 256 or more bytes are queued for output (#2). These
  writes now reach PSDK as errors and are logged as warnings, which can be many per second
  during a burst of commands. The fix for `LinuxUart` itself is planned.

## [0.1.1] - 2026-12-16

### Added

- `serde` feature in `dji-psdk` and `dji-psdk-telemetry`: `Serialize` and `Deserialize` for
  `AppInfo`, `FirmwareVersion`, `Version`, `UsbId`, `UsbBulkChannelInfo`, `UsbBulkDeviceInfo`,
  `FfsChannel` and `Frequency`.

### Fixed

- Use after free and heap corruption while PSDK connects over UART. PSDK stops its link task
  while it closes and reopens the port, but the task never stopped, as it only calls Rust
  handlers, which run with thread cancellation disabled, and it kept reading the freed port.
  PSDK now calls the hardware and file system handlers through C functions that let a pending
  cancel take effect before each call. Handles given to PSDK are keys instead of pointers, so a
  handle used after closing can no longer reach freed memory.

## [0.1.0] - 2026-12-10

Initial release of `dji-psdk-sys`, `dji-psdk` and `dji-psdk-telemetry`.

[Unreleased]: https://github.com/Garbaz/dji-psdk-rs/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/Garbaz/dji-psdk-rs/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/Garbaz/dji-psdk-rs/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/Garbaz/dji-psdk-rs/releases/tag/v0.1.0
