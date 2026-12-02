//! Turns the PSDK version reported by `dji-psdk-sys` (DEP_PAYLOADSDK_VERSION)
//! into cfgs for version-gated APIs, like the `openssl` crate does with
//! `DEP_OPENSSL_VERSION_NUMBER`. `cfg(psdk_3_13)` means "PSDK >= 3.13.1", etc.

/// Keep in sync with dji-psdk-sys/sdk-versions.txt (oldest version needs no cfg).
const GATES: &[(&str, (u32, u32, u32))] = &[
    ("psdk_3_13", (3, 13, 1)),
    ("psdk_3_14", (3, 14, 1)),
    ("psdk_3_18", (3, 18, 0)),
];

fn main() {
    let version = std::env::var("DEP_PAYLOADSDK_VERSION")
        .expect("DEP_PAYLOADSDK_VERSION not set by dji-psdk-sys");
    let parsed: Vec<u32> = version.split('.').map(|p| p.parse().unwrap()).collect();
    let version = (parsed[0], parsed[1], parsed[2]);

    for (cfg, min) in GATES {
        println!("cargo::rustc-check-cfg=cfg({cfg})");
        if version >= *min {
            println!("cargo::rustc-cfg={cfg}");
        }
    }
}
