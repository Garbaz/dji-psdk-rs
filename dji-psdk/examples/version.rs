//! Checks that the crate builds, links and runs on this machine, without an
//! aircraft: prints the PSDK version and calls into `libpayloadsdk.a`.
//!
//! ```sh
//! cargo run --example version
//! ```

fn main() {
    println!("DJI Payload SDK {}", dji_psdk::SDK_VERSION);

    // The handler is null, as no platform is registered.
    // SAFETY: the getter only reads PSDK's registered handlers.
    let osal = unsafe { dji_psdk::sys::DjiPlatform_GetOsalHandler() };
    println!(
        "libpayloadsdk.a is linked (OSAL handler registered: {})",
        !osal.is_null()
    );
}
