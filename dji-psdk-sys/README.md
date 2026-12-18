# dji-psdk-sys

[![crates.io](https://img.shields.io/crates/v/dji-psdk-sys.svg)](https://crates.io/crates/dji-psdk-sys)
[![docs.rs](https://docs.rs/dji-psdk-sys/badge.svg)](https://docs.rs/dji-psdk-sys)

Raw bindings to the [DJI Payload SDK](https://github.com/dji-sdk/Payload-SDK) (PSDK), generated
with bindgen. For a safe API, use [`dji-psdk`](https://crates.io/crates/dji-psdk), which
re-exports these bindings as `dji_psdk::sys`.

This is an unofficial project, not affiliated with DJI.

## Getting the SDK

The crate does not include DJI's SDK. It needs one of these:

- `PSDK_ROOT`: the path of a checkout of DJI's
  [Payload-SDK repository](https://github.com/dji-sdk/Payload-SDK), or of its `psdk_lib/`
  directory. The version is read from its headers.
- The `download` feature: downloads DJI's prebuilt `libpayloadsdk.a` from that repository and
  checks its SHA-256. `PSDK_VERSION` selects the version, which is the newest by default.

The supported versions are listed in
[`sdk-versions.txt`](https://github.com/Garbaz/dji-psdk-rs/blob/main/dji-psdk-sys/sdk-versions.txt).
The selected version is available as `PSDK_VERSION` in Rust, and as `DEP_PAYLOADSDK_VERSION` to
the build scripts of dependents.

## Build options

| Environment variable | |
|---|---|
| `PSDK_ROOT` | A Payload-SDK checkout, or its `psdk_lib/` directory. |
| `PSDK_VERSION` | The version to download. If `PSDK_ROOT` is set too, they must match. |
| `PSDK_LIB_DIR` | A directory with `libpayloadsdk.a`, used instead of the one found above. |

| Feature | |
|---|---|
| `download` | Downloads the SDK's library, as described above. |
| `bindgen` | Generates the bindings at build time instead of using the committed ones, for PSDK versions without them. Needs libclang, a C compiler and `PSDK_ROOT`. |

## License

Licensed under either of Apache License, Version 2.0 or MIT license, at your option. The
generated bindings contain declarations and documentation from DJI's headers, which DJI
provides under the MIT license ([LICENSE-DJI](LICENSE-DJI)).
