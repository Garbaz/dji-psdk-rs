//! Compiles the built-in OSAL (csrc/platform.c, see src/platform/mod.rs) and
//! turns the PSDK version reported by `dji-psdk-sys` (DEP_PAYLOADSDK_VERSION)
//! into cfgs for version-gated APIs, like the `openssl` crate does with
//! `DEP_OPENSSL_VERSION_NUMBER`. `cfg(psdk_3_13)` means "PSDK >= 3.13.1", etc.
//! The cfgs are relayed to module crates through this crate's `links` key,
//! as `esp-idf-hal` and `esp-idf-svc` relay ESP-IDF's.

use semver::Version;

/// Keep in sync with dji-psdk-sys/sdk-versions.txt (oldest version needs no cfg).
const GATES: &[(&str, Version)] = &[
    ("psdk_3_13", Version::new(3, 13, 1)),
    ("psdk_3_14", Version::new(3, 14, 1)),
    ("psdk_3_18", Version::new(3, 18, 0)),
];

fn main() {
    println!("cargo:rerun-if-changed=csrc/platform.c");
    cc::Build::new()
        .file("csrc/platform.c")
        .warnings(true)
        .compile("dji_psdk_platform");

    let version: Version = std::env::var("DEP_PAYLOADSDK_VERSION")
        .expect("DEP_PAYLOADSDK_VERSION not set by dji-psdk-sys")
        .parse()
        .expect("DEP_PAYLOADSDK_VERSION is a version");

    let mut enabled = Vec::new();
    for (cfg, min) in GATES {
        println!("cargo::rustc-check-cfg=cfg({cfg})");
        if version >= *min {
            println!("cargo::rustc-cfg={cfg}");
            enabled.push(*cfg);
        }
    }

    // Passed on to module crates (as DEP_DJI_PSDK_*, see the crate docs),
    // which depend on this crate rather than on dji-psdk-sys.
    let all: Vec<&str> = GATES.iter().map(|(cfg, _)| *cfg).collect();
    println!("cargo::metadata=version={version}");
    println!("cargo::metadata=cfgs={}", all.join(","));
    println!("cargo::metadata=enabled={}", enabled.join(","));
    // For module crates' tests that check their tables against the bindings.
    let bindings = std::env::var("DEP_PAYLOADSDK_BINDINGS")
        .expect("DEP_PAYLOADSDK_BINDINGS not set by dji-psdk-sys");
    println!("cargo::metadata=bindings={bindings}");
}
