//! Turns the PSDK version cfgs relayed by `dji-psdk` (DEP_DJI_PSDK_*, see its
//! crate docs) into cfgs of this crate.

fn main() {
    let var =
        |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} not set by dji-psdk"));
    for cfg in var("DEP_DJI_PSDK_CFGS").split(',') {
        println!("cargo::rustc-check-cfg=cfg({cfg})");
    }
    for cfg in var("DEP_DJI_PSDK_ENABLED")
        .split(',')
        .filter(|c| !c.is_empty())
    {
        println!("cargo::rustc-cfg={cfg}");
    }
    // For the test that checks the topic table against the bindings.
    println!(
        "cargo::rustc-env=DJI_PSDK_BINDINGS={}",
        var("DEP_DJI_PSDK_BINDINGS")
    );
}
