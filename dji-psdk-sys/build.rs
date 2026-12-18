//! Locates the DJI Payload SDK, picks the bindings matching its version, and
//! links the prebuilt static `libpayloadsdk.a` for the target.
//!
//! The SDK comes from the first of these that applies:
//!
//! 1. `PSDK_ROOT`, a checkout of DJI's Payload-SDK or its `psdk_lib/`
//!    directory. The version is read from `include/dji_version.h`.
//! 2. With the `download` feature, `libpayloadsdk.a` of `PSDK_VERSION` is
//!    downloaded from DJI's GitHub repository and checked against
//!    `sdk-checksums.txt`. The default version is the first entry of
//!    `sdk-versions.txt`.
//! 3. On docs.rs, nothing is linked, and the newest committed bindings are
//!    used.
//!
//! `PSDK_LIB_DIR` overrides the directory with `libpayloadsdk.a`.
//!
//! The bindings come from `bindings/<version>/<pointer width>.rs`, and DJI's
//! table of error messages from `bindings/<version>/errors.rs`. With the
//! `bindgen` feature, both are generated into `OUT_DIR` instead, which needs
//! libclang, a host C compiler and `PSDK_ROOT`.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use semver::Version;

#[cfg(feature = "bindgen")]
mod error_objects;
#[cfg(feature = "bindgen")]
mod zerocopy_derives;

const LIB_NAME: &str = "payloadsdk";

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    println!("cargo::rerun-if-changed=sdk-versions.txt");
    println!("cargo::rerun-if-changed=sdk-checksums.txt");
    println!("cargo::rerun-if-env-changed=DOCS_RS");

    let versions = read_sdk_versions(&manifest_dir);

    if env::var_os("DOCS_RS").is_some() {
        let version = versions[0].version.clone();
        emit_version(&version);
        emit_committed_bindings(&manifest_dir, &version, &versions);
        return;
    }

    let psdk_root = env_path("PSDK_ROOT").map(|root| {
        let root = canonicalize(&root, "PSDK_ROOT");
        // Accept both the repository root and its psdk_lib/ directory.
        if root.join("psdk_lib").is_dir() {
            root.join("psdk_lib")
        } else {
            root
        }
    });

    let (version, lib_dir) = match &psdk_root {
        Some(root) => {
            let version = read_header_version(&root.join("include"));
            if let Some(wanted) = env_version() {
                assert_eq!(
                    wanted, version,
                    "PSDK_VERSION does not match the SDK found at PSDK_ROOT"
                );
            }
            (version, root.join("lib").join(toolchain_dir()))
        }
        None => download_sdk(&manifest_dir, &out_dir, &versions),
    };
    let lib_dir = env_path("PSDK_LIB_DIR").unwrap_or(lib_dir);
    let lib_dir = canonicalize(&lib_dir, "lib");
    let lib_file = lib_dir.join(format!("lib{LIB_NAME}.a"));
    assert!(lib_file.is_file(), "{} not found", lib_file.display());

    println!("cargo::rustc-link-search=native={}", lib_dir.display());
    println!("cargo::rustc-link-lib=static={LIB_NAME}");
    println!("cargo::rerun-if-changed={}", lib_file.display());
    // `links` metadata for dependents' build scripts (DEP_PAYLOADSDK_*).
    println!("cargo::metadata=lib_dir={}", lib_dir.display());
    if let Some(root) = &psdk_root {
        println!("cargo::metadata=include={}", root.join("include").display());
    }
    emit_version(&version);

    #[cfg(feature = "bindgen")]
    {
        let root = psdk_root.as_ref().unwrap_or_else(|| {
            panic!("the `bindgen` feature needs the SDK headers: set PSDK_ROOT")
        });
        let include_dir = root.join("include");
        let bindings = generate_bindings(&manifest_dir, &include_dir, &out_dir);
        let errors = out_dir.join("errors.rs");
        error_objects::generate(&manifest_dir, &include_dir, &errors);
        emit_bindings(&bindings, &errors);
    }
    #[cfg(not(feature = "bindgen"))]
    emit_committed_bindings(&manifest_dir, &version, &versions);
}

/// A PSDK version that the crate supports, from `sdk-versions.txt`.
struct SdkVersion {
    version: Version,
    /// The tag of the version in DJI's repository.
    #[cfg_attr(not(feature = "download"), allow(dead_code))]
    git_tag: String,
}

/// Returns the supported versions, newest first.
fn read_sdk_versions(manifest_dir: &Path) -> Vec<SdkVersion> {
    let text = fs::read_to_string(manifest_dir.join("sdk-versions.txt")).unwrap();
    let versions: Vec<_> = data_lines(&text)
        .map(|fields| SdkVersion {
            version: fields[0]
                .parse()
                .unwrap_or_else(|e| panic!("sdk-versions.txt: `{}`: {e}", fields[0])),
            git_tag: fields[1].to_owned(),
        })
        .collect();
    assert!(!versions.is_empty(), "sdk-versions.txt lists no versions");
    versions
}

/// Returns the non-empty, non-comment lines of a whitespace-separated table,
/// split into fields.
fn data_lines(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split_whitespace().collect())
}

/// Reads `DJI_VERSION_MAJOR/MINOR/MODIFY` from `dji_version.h`.
fn read_header_version(include_dir: &Path) -> Version {
    let header = include_dir.join("dji_version.h");
    println!("cargo::rerun-if-changed={}", header.display());
    let text = fs::read_to_string(&header)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", header.display()));
    let define = |name: &str| -> u64 {
        text.lines()
            .find_map(|line| {
                let mut it = line.split_whitespace();
                (it.next() == Some("#define") && it.next() == Some(name))
                    .then(|| it.next()?.parse().ok())
                    .flatten()
            })
            .unwrap_or_else(|| panic!("{name} not found in {}", header.display()))
    };
    Version::new(
        define("DJI_VERSION_MAJOR"),
        define("DJI_VERSION_MINOR"),
        define("DJI_VERSION_MODIFY"),
    )
}

/// Returns the version in `PSDK_VERSION`, if it is set.
fn env_version() -> Option<Version> {
    let v = env_var("PSDK_VERSION")?;
    Some(
        v.parse()
            .unwrap_or_else(|e| panic!("PSDK_VERSION={v} is not a version: {e}")),
    )
}

/// Passes the PSDK version to dependents' build scripts, as
/// `DEP_PAYLOADSDK_VERSION`, and to this crate's code.
fn emit_version(version: &Version) {
    println!("cargo::metadata=version={version}");
    println!("cargo::rustc-env=DJI_PSDK_VERSION={version}");
}

/// Passes the paths of the bindings and the error table to this crate's
/// code.
fn emit_bindings(bindings: &Path, errors: &Path) {
    println!("cargo::rustc-env=DJI_PSDK_BINDINGS={}", bindings.display());
    println!("cargo::rustc-env=DJI_PSDK_ERRORS={}", errors.display());
}

/// Passes the committed bindings and error table for `version` and the
/// target's pointer width to this crate's code.
#[cfg_attr(feature = "bindgen", allow(dead_code))]
fn emit_committed_bindings(manifest_dir: &Path, version: &Version, versions: &[SdkVersion]) {
    let width = env::var("CARGO_CFG_TARGET_POINTER_WIDTH").unwrap();
    let dir = manifest_dir.join(format!("bindings/{version}"));
    let path = dir.join(format!("{width}.rs"));
    if !path.is_file() {
        let supported: Vec<_> = versions.iter().map(|v| v.version.to_string()).collect();
        panic!(
            "dji-psdk-sys has no bindings for PSDK {version} ({width}-bit). Supported versions: {}. \
             Use one of those, or enable the `bindgen` feature to generate bindings (needs libclang).",
            supported.join(", ")
        );
    }
    emit_bindings(&path, &dir.join("errors.rs"));
}

/// Generates the bindings from the headers in `include_dir` and returns
/// their path.
#[cfg(feature = "bindgen")]
fn generate_bindings(manifest_dir: &Path, include_dir: &Path, out_dir: &Path) -> PathBuf {
    println!("cargo::rerun-if-changed=wrapper.h");
    println!("cargo::rerun-if-changed=libc-stubs");
    println!("cargo::rerun-if-env-changed=LIBCLANG_PATH");

    // The output depends on the libclang version: newer versions attach doc
    // comments to macros, for example. So the version is recorded, and
    // generate-bindings.sh checks it.
    let libclang = match bindgen::clang_version().parsed {
        Some((major, minor)) => format!("{major}.{minor}"),
        None => "unknown".to_owned(),
    };

    let bindings = bindgen::Builder::default()
        .header(manifest_dir.join("wrapper.h").display().to_string())
        .clang_arg(format!("-I{}", include_dir.display()))
        // Don't parse the host's libc headers: clang's own freestanding
        // stdint.h/stddef.h/stdbool.h give the correct types for the target, and
        // the libc headers the PSDK includes but doesn't use are empty stubs.
        // This makes the output depend only on the target, not on the machine.
        .clang_args(["-ffreestanding", "-nostdlibinc"])
        .clang_arg(format!("-I{}", manifest_dir.join("libc-stubs").display()))
        // Only items declared in the SDK headers.
        .allowlist_file(format!(
            "{}/dji_.*\\.h",
            regex::escape(&include_dir.display().to_string())
        ))
        // Keep the generated code compatible with the crate's MSRV.
        .rust_target(bindgen::RustTarget::stable(85, 0).unwrap())
        .derive_default(true)
        .merge_extern_blocks(true)
        // Edition 2024: unsafe ops inside generated `unsafe fn`s need explicit blocks.
        .wrap_unsafe_ops(true)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        // Printed with prettyplease below, after adding the derives.
        .formatter(bindgen::Formatter::None)
        .generate()
        .expect("bindgen should generate the bindings");

    let mut file = syn::parse_file(&bindings.to_string()).expect("bindgen's output should parse");
    zerocopy_derives::add_zerocopy_derives(&mut file);
    // The header comment is written here, as syn drops bindgen's own.
    // generate-bindings.sh checks it.
    let src = format!(
        "// Generated by bindgen with libclang {libclang}; zerocopy derives added by zerocopy_derives.rs.\n\n{}",
        prettyplease::unparse(&file)
    );
    let path = out_dir.join("bindings.rs");
    fs::write(&path, src).expect("OUT_DIR should be writable");
    path
}

/// Downloads DJI's library for `PSDK_VERSION`, or reuses an earlier
/// download, and returns the version and the library's directory.
#[cfg(feature = "download")]
fn download_sdk(
    manifest_dir: &Path,
    out_dir: &Path,
    versions: &[SdkVersion],
) -> (Version, PathBuf) {
    use sha2::{Digest, Sha256};

    let version = env_version().unwrap_or_else(|| versions[0].version.clone());
    let sdk = versions
        .iter()
        .find(|v| v.version == version)
        .unwrap_or_else(|| {
            let supported: Vec<_> = versions.iter().map(|v| v.version.to_string()).collect();
            panic!(
                "PSDK_VERSION={version} is not supported; use one of {}",
                supported.join(", ")
            )
        });
    let toolchain = toolchain_dir();

    let checksums = fs::read_to_string(manifest_dir.join("sdk-checksums.txt")).unwrap();
    let expected = data_lines(&checksums)
        .find(|f| f[0] == version.to_string() && f[1] == toolchain)
        .map(|f| f[2].to_owned())
        .unwrap_or_else(|| panic!("no checksum for PSDK {version} / {toolchain}"));

    let lib_dir = out_dir.join(format!("psdk-{version}/{toolchain}"));
    let lib_file = lib_dir.join(format!("lib{LIB_NAME}.a"));
    let sha256 = |bytes: &[u8]| base16ct::lower::encode_string(&Sha256::digest(bytes));

    let cached = fs::read(&lib_file).ok().filter(|b| sha256(b) == expected);
    if cached.is_none() {
        let url = format!(
            "https://raw.githubusercontent.com/dji-sdk/Payload-SDK/{}/psdk_lib/lib/{toolchain}/lib{LIB_NAME}.a",
            sdk.git_tag
        );
        let bytes = ureq::get(&url)
            .call()
            .and_then(|mut r| r.body_mut().with_config().limit(64 << 20).read_to_vec())
            .unwrap_or_else(|e| panic!("downloading {url} failed: {e}"));
        let actual = sha256(&bytes);
        assert_eq!(actual, expected, "checksum mismatch for {url}");
        fs::create_dir_all(&lib_dir).unwrap();
        fs::write(&lib_file, bytes).unwrap();
    }
    (version, lib_dir)
}

#[cfg(not(feature = "download"))]
fn download_sdk(_: &Path, _: &Path, _: &[SdkVersion]) -> (Version, PathBuf) {
    panic!(
        "dji-psdk-sys needs the DJI Payload SDK. Either set PSDK_ROOT to a checkout of \
         https://github.com/dji-sdk/Payload-SDK (the version DJI recommends for your aircraft), \
         or enable the `download` feature (and optionally set PSDK_VERSION)."
    )
}

/// Returns the directory under `psdk_lib/lib/` with DJI's library for the
/// Rust target.
fn toolchain_dir() -> &'static str {
    let var = |k: &str| env::var(k).unwrap_or_default();
    let (os, target_env, arch, abi) = (
        var("CARGO_CFG_TARGET_OS"),
        var("CARGO_CFG_TARGET_ENV"),
        var("CARGO_CFG_TARGET_ARCH"),
        var("CARGO_CFG_TARGET_ABI"),
    );

    match (
        os.as_str(),
        target_env.as_str(),
        arch.as_str(),
        abi.as_str(),
    ) {
        ("linux", "gnu", "x86_64", _) => "x86_64-linux-gnu-gcc",
        ("linux", "gnu", "aarch64", _) => "aarch64-linux-gnu-gcc",
        ("linux", "gnu", "arm", "eabihf") => "arm-linux-gnueabihf-gcc",
        ("linux", "gnu", "arm", "eabi") => "arm-linux-gnueabi-gcc",
        _ => panic!(
            "DJI ships no prebuilt libpayloadsdk.a for target `{}`, only for x86_64, \
             aarch64 and armv7 *-linux-gnu*. Set PSDK_LIB_DIR to use another library.",
            var("TARGET")
        ),
    }
}

/// Returns the environment variable `key`, treating an empty value as unset,
/// and rebuilds when it changes.
fn env_var(key: &str) -> Option<String> {
    println!("cargo::rerun-if-env-changed={key}");
    env::var(key).ok().filter(|v| !v.is_empty())
}

fn env_path(key: &str) -> Option<PathBuf> {
    env_var(key).map(PathBuf::from)
}

/// Returns `p` as an absolute path, or panics with `what` in the message.
fn canonicalize(p: &Path, what: &str) -> PathBuf {
    p.canonicalize()
        .unwrap_or_else(|e| panic!("PSDK {what} path `{}`: {e}", p.display()))
}
