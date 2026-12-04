//! Safe Rust API for the DJI Payload SDK, built on [`dji_psdk_sys`].
//!
//! This crate is the place for idiomatic wrappers (RAII handles, `Result`s,
//! closures instead of C callbacks). Anything not wrapped yet is reachable via
//! the re-exported raw bindings in [`sys`].

pub use dji_psdk_sys as sys;

mod callback;
mod error;
mod ffi;
pub mod platform;

pub use error::{Error, Result, check};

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
