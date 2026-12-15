//! Safe Rust API for the DJI Payload SDK, built on [`dji_psdk_sys`].
//!
//! This crate sets up and starts PSDK. PSDK's modules, such as telemetry,
//! cameras and widgets, are wrapped by separate crates like
//! `dji-psdk-telemetry`. Each of them takes a [module token](module) from
//! this crate.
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
//! - [`ffi`]: running Rust code that PSDK calls, for module crates.
//!
//! Anything not wrapped yet is available as raw bindings in [`sys`]. The
//! safe API uses PSDK's data structs from there as they are.
//!
//! # Building
//!
//! The crate links DJI's prebuilt library, which it does not include. The
//! `download` feature fetches it at build time. Alternatively, `PSDK_ROOT`
//! points at a checkout of DJI's
//! [Payload-SDK repository](https://github.com/dji-sdk/Payload-SDK).
//! `PSDK_VERSION` selects the version to download, and [`SDK_VERSION`] is
//! the one in use. The
//! [`dji-psdk-sys` README](https://github.com/Garbaz/dji-psdk-rs/tree/main/dji-psdk-sys)
//! lists all build options.
//!
//! # Serde
//!
//! The `serde` feature implements [serde](https://serde.rs)'s `Serialize`
//! and `Deserialize` for the configuration and data types, such as
//! [`AppInfo`], for example to read them from a configuration file.
//!
//! # Writing a crate for a PSDK module
//!
//! A module crate depends on this crate only, not on `dji-psdk-sys`, and
//! uses [`sys`] for the raw API. Its handle takes the module's token, as
//! described in [`module`]. Its callbacks follow the rules in [`ffi`], and
//! its errors wrap [`Error`].
//!
//! For version-gated APIs, the module crate's build script can read the PSDK
//! version from three variables that this crate sets:
//!
//! - `DEP_DJI_PSDK_VERSION`: the version, such as `3.18.0`.
//! - `DEP_DJI_PSDK_CFGS`: all version cfgs, comma-separated.
//! - `DEP_DJI_PSDK_ENABLED`: the version cfgs that apply.
//!
//! `cfg(psdk_3_13)` means "PSDK 3.13.1 or newer", and so on:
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

/// The PSDK version this crate was built against.
pub const SDK_VERSION: Version = Version {
    major: sys::DJI_VERSION_MAJOR,
    minor: sys::DJI_VERSION_MINOR,
    patch: sys::DJI_VERSION_MODIFY,
    build: sys::DJI_VERSION_BUILD,
};

/// A PSDK version, with DJI's build number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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
