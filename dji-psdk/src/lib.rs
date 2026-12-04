//! Safe Rust API for the DJI Payload SDK, built on [`dji_psdk_sys`].
//!
//! ```no_run
//! use dji_psdk::platform::{Platform, linux::LinuxUart};
//! use dji_psdk::telemetry::{Frequency, topic};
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
//! let telemetry = psdk.telemetry()?;
//! telemetry.subscribe::<topic::Velocity>(Frequency::Hz10)?;
//! let (velocity, _) = telemetry.latest::<topic::Velocity>()?;
//! # Ok(()) }
//! ```
//!
//! - [`platform`]: the OS and hardware functions PSDK needs.
//! - [`Psdk`]: initializing and starting PSDK, once per process.
//! - [`telemetry`]: aircraft data subscription.
//!
//! Anything not wrapped yet is reachable through the raw bindings in [`sys`].
//! Data structs are re-exported from there rather than duplicated.

pub use dji_psdk_sys as sys;

mod callback;
mod error;
mod ffi;
pub mod platform;
mod session;
pub mod telemetry;

pub use error::{Error, Result, ReturnCode, check};
pub use session::{AppInfo, FirmwareVersion, Psdk, PsdkBuilder, PsdkSetup};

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
