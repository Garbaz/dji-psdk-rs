# dji-psdk-sys

[![crates.io](https://img.shields.io/crates/v/dji-psdk-sys.svg)](https://crates.io/crates/dji-psdk-sys)
[![docs.rs](https://docs.rs/dji-psdk-sys/badge.svg)](https://docs.rs/dji-psdk-sys)
[![MSRV](https://img.shields.io/badge/MSRV-1.85-blue.svg)](https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/)

Raw FFI bindings to the [DJI Payload SDK](https://github.com/dji-sdk/Payload-SDK) (PSDK),
generated with [bindgen](https://rust-lang.github.io/rust-bindgen/). For a safe API, use
[`dji-psdk`](https://crates.io/crates/dji-psdk).

Unofficial, not affiliated with DJI. See the
[repository README](https://github.com/Garbaz/dji-psdk-rs) for supported aircraft and targets.

## SDK

The crate does not include DJI's SDK. It needs one of:

- `PSDK_ROOT`: path to a [Payload-SDK](https://github.com/dji-sdk/Payload-SDK) checkout.
  The version is read from its headers.
- The `download` feature: downloads `libpayloadsdk.a` for `PSDK_VERSION` (default: newest)
  from DJI's GitHub repository and verifies its SHA-256.

Supported versions: 3.18.0, 3.14.1, 3.13.1, 3.9.2 (see `sdk-versions.txt`). The selected
version is available as `PSDK_VERSION` in Rust and as `DEP_PAYLOADSDK_VERSION` to dependent
build scripts.

## Features

- `download`: see above.
- `bindgen`: generate the bindings at build time instead of using the committed ones.
  Needs libclang and `PSDK_ROOT`; allows PSDK versions without committed bindings.

## Environment variables

| Variable | Meaning |
|---|---|
| `PSDK_ROOT` | Payload-SDK checkout (or its `psdk_lib/` directory). |
| `PSDK_VERSION` | Version to download; must match `PSDK_ROOT` if both are set. |
| `PSDK_LIB_DIR` | Directory containing `libpayloadsdk.a`, overriding both of the above. |

## License

MIT OR Apache-2.0. The generated bindings contain declarations and documentation from DJI's
headers, which DJI provides under the MIT license ([LICENSE-DJI](LICENSE-DJI)).
