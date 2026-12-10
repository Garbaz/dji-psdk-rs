//! Compiles the built-in OSAL in `csrc/platform.c`, and turns the PSDK
//! version that `dji-psdk-sys` reports in `DEP_PAYLOADSDK_VERSION` into cfgs
//! for version-gated APIs. `cfg(psdk_3_13)` means PSDK 3.13.1 or newer, and
//! so on. The cfgs are relayed to module crates through this crate's
//! `links` key.

// The openssl crate derives cfgs from `DEP_OPENSSL_VERSION_NUMBER` the same
// way, and esp-idf-hal and esp-idf-svc relay ESP-IDF's like this.

use semver::Version;

/// The version cfgs and the versions they stand for.
///
/// Keep in sync with `dji-psdk-sys/sdk-versions.txt`. The oldest version
/// needs no cfg.
const GATES: &[(&str, Version)] = &[
    ("psdk_3_13", Version::new(3, 13, 1)),
    ("psdk_3_14", Version::new(3, 14, 1)),
    ("psdk_3_18", Version::new(3, 18, 0)),
];

fn main() {
    println!("cargo::rerun-if-changed=csrc/platform.c");
    cc::Build::new()
        .file("csrc/platform.c")
        .warnings(true)
        .compile("dji_psdk_platform");

    let version: Version = std::env::var("DEP_PAYLOADSDK_VERSION")
        .expect("dji-psdk-sys should set DEP_PAYLOADSDK_VERSION")
        .parse()
        .expect("DEP_PAYLOADSDK_VERSION should be a version");

    let mut enabled = Vec::new();
    for (cfg, min) in GATES {
        println!("cargo::rustc-check-cfg=cfg({cfg})");
        if version >= *min {
            println!("cargo::rustc-cfg={cfg}");
            enabled.push(*cfg);
        }
    }

    // Passed on to module crates as DEP_DJI_PSDK_*, as they depend on this
    // crate rather than on dji-psdk-sys. The crate docs describe them.
    let all: Vec<&str> = GATES.iter().map(|(cfg, _)| *cfg).collect();
    println!("cargo::metadata=version={version}");
    println!("cargo::metadata=cfgs={}", all.join(","));
    println!("cargo::metadata=enabled={}", enabled.join(","));
}
