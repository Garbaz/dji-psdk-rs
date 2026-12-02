//! Smoke test: prints the PSDK version and proves libpayloadsdk links.
//! Run with `cargo run --example version`.

fn main() {
    println!("DJI Payload SDK {}", dji_psdk::SDK_VERSION);

    // Calls into libpayloadsdk.a; null until DjiPlatform_RegOsalHandler is called.
    let osal = unsafe { dji_psdk::sys::DjiPlatform_GetOsalHandler() };
    println!("OSAL handler registered: {}", !osal.is_null());
}
