# dji-psdk

[![crates.io](https://img.shields.io/crates/v/dji-psdk.svg)](https://crates.io/crates/dji-psdk)
[![docs.rs](https://docs.rs/dji-psdk/badge.svg)](https://docs.rs/dji-psdk)
[![CI](https://github.com/Garbaz/dji-psdk-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/Garbaz/dji-psdk-rs/actions/workflows/ci.yml)

A safe Rust API for the [DJI Payload SDK](https://github.com/dji-sdk/Payload-SDK) (PSDK),
DJI's C library for payloads and onboard computers on DJI enterprise drones.

**This is an unofficial project, not affiliated with DJI.**

| Crate                                                      |                                                                       |
| ---------------------------------------------------------- | --------------------------------------------------------------------- |
| [`dji-psdk`](https://docs.rs/dji-psdk)                     | Initializes PSDK and provides the OS and hardware functions it needs. |
| [`dji-psdk-sys`](https://docs.rs/dji-psdk-sys)             | Raw bindings to the whole C API.                                      |
| [`dji-psdk-telemetry`](https://docs.rs/dji-psdk-telemetry) | Subscribes to aircraft data.                                          |

PSDK's other modules can be wrapped by further crates on top of `dji-psdk`. Its documentation
describes how.

## Usage

The crates need DJI's prebuilt library. The `download` feature can be used to fetch them at build time:

```sh
cargo add dji-psdk --features download
cargo add dji-psdk-telemetry
```

```rust,no_run
use dji_psdk::platform::{Platform, linux::LinuxUart};
use dji_psdk::{AppInfo, Psdk};
use dji_psdk_telemetry::{Frequency, Telemetry, topic};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = AppInfo {
        name: "my payload".into(),
        id: "...".into(),
        key: "...".into(),
        license: "...".into(),
        developer_account: "me@example.com".into(),
        baud_rate: 921_600,
    };
    let psdk = Psdk::builder(Platform::new(LinuxUart::new("/dev/ttyUSB0")), app)
        .init()?
        .start()?;

    let telemetry = Telemetry::open(psdk.fc_subscription)?;
    telemetry.subscribe_with::<topic::Quaternion>(Frequency::Hz10, |q, _timestamp| {
        println!("{} {} {} {}", { q.q0 }, { q.q1 }, { q.q2 }, { q.q3 });
    })?;
    loop {
        std::thread::park();
    }
}
```

Running it needs an app registration on the [DJI developer site](https://developer.dji.com/).

For a complete example program see [`dji-psdk-telemetry/examples`](https://github.com/Garbaz/dji-psdk-rs/blob/main/dji-psdk-telemetry/examples/telemetry.rs).

## PSDK versions

The crates support PSDK 3.9.2, 3.13.1, 3.14.1 and 3.18.0. DJI's
[documentation](https://developer.dji.com/doc/payload-sdk-tutorial/en/) lists which version each
aircraft needs. APIs that DJI added in a version are only available when building against it.

The `download` feature uses the newest version. `PSDK_VERSION` selects another, for example in
`.cargo/config.toml`:

```toml
[env]
PSDK_VERSION = "3.9.2"
```

Instead of downloading, `PSDK_ROOT` can point at a checkout of DJI's
[Payload-SDK repository](https://github.com/dji-sdk/Payload-SDK). The
[`dji-psdk-sys` README](https://github.com/Garbaz/dji-psdk-rs/tree/main/dji-psdk-sys) lists all
build options.

## Targets

DJI ships its library for Linux only, so the crates build for `x86_64-unknown-linux-gnu`,
`aarch64-unknown-linux-gnu`, `armv7-unknown-linux-gnueabihf` and `arm-unknown-linux-gnueabi`.

`dji-psdk` compiles a small C file, so cross-compiling needs the target's C compiler, which also
serves as the linker, e.g.:

```sh
rustup target add aarch64-unknown-linux-gnu
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    cargo build --target aarch64-unknown-linux-gnu
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/Garbaz/dji-psdk-rs/blob/main/LICENSE-APACHE))
- MIT license ([LICENSE-MIT](https://github.com/Garbaz/dji-psdk-rs/blob/main/LICENSE-MIT))

at your option. The DJI Payload SDK itself is subject to DJI's terms.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions. [CONTRIBUTING.md](https://github.com/Garbaz/dji-psdk-rs/blob/main/CONTRIBUTING.md) describes how to
build and test.
