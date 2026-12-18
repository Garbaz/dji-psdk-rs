# Contributing

## Building and testing

```sh
git clone --recurse-submodules https://github.com/Garbaz/dji-psdk-rs.git
cd dji-psdk-rs
cargo test
```

Inside the repository, `.cargo/config.toml` points `PSDK_ROOT` at the PSDK submodule,
`dji-psdk-sys/Payload-SDK`, which is at the newest supported version. To test another version,
use the `download` feature:

```sh
PSDK_ROOT= PSDK_VERSION=3.9.2 cargo test --workspace --features dji-psdk/download
```

CI also runs the tests on aarch64 and armv7 under qemu, with every supported PSDK version, and
on the MSRV.

## Bindings

`dji-psdk-sys/bindings/<version>/{64,32}.rs` are generated from the PSDK headers that
`dji-psdk-sys/wrapper.h` includes, one file per pointer width. x86_64 and aarch64 produce the
same output, which the generation script checks. `bindings/<version>/errors.rs` is DJI's table
of error messages, the `DJI_ERROR_OBJECTS` macro in `dji_error.h`, read by
`dji-psdk-sys/error_objects.rs`. The bindgen configuration is in `dji-psdk-sys/build.rs`, used
both by the `bindgen` feature and by `dji-psdk-sys/generate-bindings.sh`.

bindgen's output depends on the libclang version, so the committed files come from the
**Generate bindings** workflow, which pins libclang 21. On every pull request, it also
regenerates them and fails if the committed files differ. To update them, for example after
adding a version to `dji-psdk-sys/sdk-versions.txt`:

1. Push the change to a branch named `generate/<something>`, or run the workflow manually on
   any branch. The workflow commits the regenerated bindings and `sdk-checksums.txt` to it.
2. Once the workflow has committed, open a pull request from that branch. GitHub runs no
   workflows for the bot's commit itself, so a pull request opened earlier lacks checks for it.

A new version also needs adding to the list in `README.md`, and to the cfgs in
`dji-psdk/build.rs` if APIs depend on it.

`generate-bindings.sh` also runs locally, for experiments. It needs `jq`, libclang, a C
compiler, and `rustup target add aarch64-unknown-linux-gnu armv7-unknown-linux-gnueabihf`. With a libclang
other than 21, the output differs slightly. `LIBCLANG_PATH` selects one, for example
`/usr/lib/llvm21/lib` on Arch or `/usr/lib/llvm-21/lib` on Debian and Ubuntu.
