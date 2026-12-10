//! Safe Rust API for the DJI Payload SDK, built on [`dji_psdk_sys`].
//!
//! This crate is the core: it sets up and starts PSDK. PSDK's modules
//! (telemetry, cameras, widgets, ...) are wrapped by separate crates, such as
//! `dji-psdk-telemetry`, which take a [module token](module) from here.
//!
//! ```no_run
//! use dji_psdk::platform::{Platform, linux::LinuxUart};
//! use dji_psdk::{AppInfo, Psdk};
//!
//! # fn main() -> dji_psdk::Result<()> {
//! let platform = Platform::new(LinuxUart::new("/dev/ttyUSB0"));
//! let app = AppInfo {
//!     name: "my payload".into(),
//!     id: "123456".into(),
//!     key: "...".into(),
//!     license: "...".into(),
//!     developer_account: "me@example.com".into(),
//!     baud_rate: 921_600,
//! };
//! let psdk = Psdk::builder(platform, app).init()?.start()?;
//!
//! // With dji-psdk-telemetry:
//! // let telemetry = dji_psdk_telemetry::Telemetry::open(psdk.fc_subscription)?;
//! # Ok(()) }
//! ```
//!
//! - [`platform`]: the OS and hardware functions PSDK needs.
//! - [`Psdk`]: initializing and starting PSDK, once per process.
//! - [`module`]: the tokens that module crates take.
//! - [`ffi`]: for module crates, running Rust code that PSDK calls.
//!
//! Anything not wrapped yet is reachable through the raw bindings in [`sys`].
//! Data structs are re-exported from there rather than duplicated.
//!
//! # Writing a crate for a PSDK module
//!
//! A module crate depends on this crate only (not on `dji-psdk-sys`) and
//! uses [`sys`] for the raw API. Its handle takes the module's token (see
//! [`module`] for what a token guarantees and the open/close convention),
//! its callbacks follow the rules in [`ffi`], and its errors wrap [`Error`].
//!
//! The PSDK version is available to the module crate's build script, for
//! version-gated APIs: this crate sets `DEP_DJI_PSDK_VERSION` (e.g.
//! `3.18.0`), `DEP_DJI_PSDK_CFGS` (all version cfgs, comma-separated) and
//! `DEP_DJI_PSDK_ENABLED` (those that apply). `cfg(psdk_3_13)` means
//! "PSDK 3.13.1 or newer", and so on:
//!
//! ```no_run
//! // In `fn main` of the module crate's build.rs:
//! for cfg in std::env::var("DEP_DJI_PSDK_CFGS").unwrap().split(',') {
//!     println!("cargo::rustc-check-cfg=cfg({cfg})");
//! }
//! for cfg in std::env::var("DEP_DJI_PSDK_ENABLED").unwrap().split(',') {
//!     if !cfg.is_empty() {
//!         println!("cargo::rustc-cfg={cfg}");
//!     }
//! }
//! ```

pub use dji_psdk_sys as sys;

mod callback;
mod error;
pub mod ffi;
pub mod module;
pub mod platform;
mod session;

pub use error::{Error, Result, ReturnCode, check};
pub use session::{AppInfo, FirmwareVersion, PayloadModules, Psdk, PsdkBuilder, PsdkSetup};

/// Version of the PSDK headers/library this crate was built against.
pub const SDK_VERSION: Version = Version {
    major: sys::DJI_VERSION_MAJOR,
    minor: sys::DJI_VERSION_MINOR,
    patch: sys::DJI_VERSION_MODIFY,
    build: sys::DJI_VERSION_BUILD,
};

/// PSDK version triple plus DJI's build number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub build: u32,
}

impl core::fmt::Display for Version {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{}.{}.{} (build {})",
            self.major, self.minor, self.patch, self.build
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_cfgs_match_sdk_version() {
        let v = (SDK_VERSION.major, SDK_VERSION.minor, SDK_VERSION.patch);
        assert_eq!(cfg!(psdk_3_13), v >= (3, 13, 1));
        assert_eq!(cfg!(psdk_3_14), v >= (3, 14, 1));
        assert_eq!(cfg!(psdk_3_18), v >= (3, 18, 0));
    }
}
