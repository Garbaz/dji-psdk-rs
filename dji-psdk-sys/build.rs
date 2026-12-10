//! Locates the DJI Payload SDK, picks the bindings matching its version, and
//! links the prebuilt static `libpayloadsdk.a` for the target.
//!
//! Where the SDK comes from (first match wins):
//! 1. `PSDK_ROOT`: a DJI Payload-SDK checkout (or its `psdk_lib/` directory). The
//!    version is read from `include/dji_version.h`.
//! 2. With the `download` feature: `libpayloadsdk.a` is fetched from DJI's GitHub
//!    repository for `PSDK_VERSION` (default: the first entry of `sdk-versions.txt`)
//!    and verified against `sdk-checksums.txt`.
//! 3. On docs.rs: nothing is linked; the newest committed bindings are used.
//!
//! Other environment variables:
//! - `PSDK_LIB_DIR`: directory containing `libpayloadsdk.a`, overriding the above.
//!
//! The bindings come from `bindings/<version>/<pointer width>.rs`, or are generated
//! into `OUT_DIR` with the `bindgen` feature (needs libclang and `PSDK_ROOT`).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use semver::Version;

#[cfg(feature = "bindgen")]
mod zerocopy_derives;

const LIB_NAME: &str = "payloadsdk";

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=sdk-versions.txt");
    println!("cargo:rerun-if-changed=sdk-checksums.txt");
    println!("cargo:rerun-if-env-changed=DOCS_RS");

    let versions = read_sdk_versions(&manifest_dir);

    if env::var_os("DOCS_RS").is_some() {
        let version = versions[0].version.clone();
        emit_version(&version);
        emit_bindings(&committed_bindings(&manifest_dir, &version, &versions));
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

    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=static={LIB_NAME}");
    println!("cargo:rerun-if-changed={}", lib_file.display());
    // `links` metadata for dependents' build scripts (DEP_PAYLOADSDK_*).
    println!("cargo:lib_dir={}", lib_dir.display());
    if let Some(root) = &psdk_root {
        println!("cargo:include={}", root.join("include").display());
    }
    emit_version(&version);

    #[cfg(feature = "bindgen")]
    {
        let root = psdk_root.as_ref().unwrap_or_else(|| {
            panic!("the `bindgen` feature needs the SDK headers: set PSDK_ROOT")
        });
        emit_bindings(&generate_bindings(
            &manifest_dir,
            &root.join("include"),
            &out_dir,
        ));
    }
    #[cfg(not(feature = "bindgen"))]
    emit_bindings(&committed_bindings(&manifest_dir, &version, &versions));
}

struct SdkVersion {
    version: Version,
    #[cfg_attr(not(feature = "download"), allow(dead_code))]
    git_tag: String,
}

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

/// Non-empty, non-comment lines of a whitespace-separated table.
fn data_lines(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split_whitespace().collect())
}

/// Reads `DJI_VERSION_MAJOR/MINOR/MODIFY` from `dji_version.h`.
fn read_header_version(include_dir: &Path) -> Version {
    let header = include_dir.join("dji_version.h");
    println!("cargo:rerun-if-changed={}", header.display());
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

/// The `PSDK_VERSION` environment variable, if set.
fn env_version() -> Option<Version> {
    let v = env_var("PSDK_VERSION")?;
    Some(
        v.parse()
            .unwrap_or_else(|e| panic!("PSDK_VERSION={v} is not a version: {e}")),
    )
}

fn emit_version(version: &Version) {
    // DEP_PAYLOADSDK_VERSION for dependents (e.g. to enable version-gated APIs).
    println!("cargo:version={version}");
    println!("cargo:rustc-env=DJI_PSDK_VERSION={version}");
}

fn emit_bindings(path: &Path) {
    println!("cargo:rustc-env=DJI_PSDK_BINDINGS={}", path.display());
    // DEP_PAYLOADSDK_BINDINGS for dependents (dji-psdk checks its tables against it).
    println!("cargo:bindings={}", path.display());
}

#[cfg_attr(feature = "bindgen", allow(dead_code))]
fn committed_bindings(manifest_dir: &Path, version: &Version, versions: &[SdkVersion]) -> PathBuf {
    let width = env::var("CARGO_CFG_TARGET_POINTER_WIDTH").unwrap();
    let path = manifest_dir.join(format!("bindings/{version}/{width}.rs"));
    if !path.is_file() {
        let supported: Vec<_> = versions.iter().map(|v| v.version.to_string()).collect();
        panic!(
            "dji-psdk-sys has no bindings for PSDK {version} ({width}-bit). Supported versions: {}. \
             Use one of those, or enable the `bindgen` feature to generate bindings (needs libclang).",
            supported.join(", ")
        );
    }
    path
}

#[cfg(feature = "bindgen")]
fn generate_bindings(manifest_dir: &Path, include_dir: &Path, out_dir: &Path) -> PathBuf {
    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed=libc-stubs");
    println!("cargo:rerun-if-env-changed=LIBCLANG_PATH");

    // The output depends on the libclang version (e.g. newer versions attach doc
    // comments to macros), so record it; generate-bindings.sh checks it.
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
        .expect("Unable to generate PSDK bindings");

    let mut file = syn::parse_file(&bindings.to_string()).expect("bindgen's output parses");
    zerocopy_derives::add_zerocopy_derives(&mut file);
    // A comment, as syn drops bindgen's own; generate-bindings.sh checks it.
    let src = format!(
        "// Generated by bindgen with libclang {libclang}; zerocopy derives added by zerocopy_derives.rs.\n\n{}",
        prettyplease::unparse(&file)
    );
    let path = out_dir.join("bindings.rs");
    fs::write(&path, src).expect("Couldn't write bindings");
    path
}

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

/// Maps the Rust target to the toolchain directory DJI ships under `psdk_lib/lib/`.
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
            "dji-psdk-sys: DJI ships no prebuilt libpayloadsdk.a for target `{}` \
             (available: x86_64/aarch64/armv7 *-linux-gnu*). Set PSDK_LIB_DIR to override.",
            var("TARGET")
        ),
    }
}

fn env_var(key: &str) -> Option<String> {
    println!("cargo:rerun-if-env-changed={key}");
    env::var(key).ok().filter(|v| !v.is_empty())
}

fn env_path(key: &str) -> Option<PathBuf> {
    env_var(key).map(PathBuf::from)
}

fn canonicalize(p: &Path, what: &str) -> PathBuf {
    p.canonicalize()
        .unwrap_or_else(|e| panic!("PSDK {what} path `{}`: {e}", p.display()))
}
