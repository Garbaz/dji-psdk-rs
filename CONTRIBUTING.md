# Contributing

## Building and testing

```sh
git clone --recurse-submodules https://github.com/Garbaz/dji-psdk-rs.git
cd dji-psdk-rs
cargo test
```

Inside the repository, `.cargo/config.toml` points `PSDK_ROOT` at the PSDK submodule
(`dji-psdk-sys/Payload-SDK`, the newest supported version). To test another version, use the
`download` feature:

```sh
PSDK_ROOT= PSDK_VERSION=3.9.2 cargo test --workspace --features dji-psdk/download
```

CI additionally runs the tests on aarch64 and armv7 under qemu, with every supported PSDK
version, and on the MSRV.

## Bindings

`dji-psdk-sys/bindings/<version>/{64,32}.rs` are generated from the PSDK headers listed in
`dji-psdk-sys/wrapper.h`, one file per pointer width (x86_64 and aarch64 produce identical
output; the generation script checks this). The bindgen configuration lives in
`dji-psdk-sys/build.rs` and is used both by the `bindgen` feature and by
`dji-psdk-sys/generate-bindings.sh`.

bindgen's output depends on the libclang version, so the committed files are produced by the
**Generate bindings** workflow, which pins libclang 21. To update them, e.g. after adding a
version to `dji-psdk-sys/sdk-versions.txt`:

1. Push your change to a branch named `generate/<something>` (or run the workflow manually on
   any branch). The workflow commits regenerated bindings and `sdk-checksums.txt` to it.
2. Open a pull request from that branch.

`generate-bindings.sh` also runs locally (it needs `jq`, libclang and
`rustup target add aarch64-unknown-linux-gnu armv7-unknown-linux-gnueabihf`). With a libclang
other than 21, the output differs slightly; select one with `LIBCLANG_PATH`
(e.g. `/usr/lib/llvm21/lib` on Arch, `/usr/lib/llvm-21/lib` on Debian/Ubuntu).
