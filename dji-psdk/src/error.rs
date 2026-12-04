use core::fmt;
use core::num::NonZeroU64;

use crate::sys;

/// Result type of the safe wrappers.
pub type Result<T, E = Error> = core::result::Result<T, E>;

/// A non-success PSDK return code (`T_DjiReturnCode`).
///
/// PSDK codes are 64 bit: bits 32..40 hold the module (`E_DjiErrorModule`),
/// the low 32 bits hold a module-specific raw code.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Error(NonZeroU64);

/// Converts a PSDK return code into a `Result`.
///
/// ```
/// use dji_psdk::{check, sys};
/// assert!(check(sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_SUCCESS as _).is_ok());
/// ```
#[inline]
pub fn check(code: sys::T_DjiReturnCode) -> Result<()> {
    match NonZeroU64::new(code) {
        None => Ok(()),
        Some(code) => Err(Error(code)),
    }
}

/// The error for a well-known non-success code.
pub(crate) fn from_code(code: sys::DjiErrorCode) -> Error {
    // `DjiErrorCode` is `c_ulong` on 64-bit targets but `c_ulonglong` on armv7.
    #[allow(clippy::useless_conversion)]
    let code = u64::from(code);
    Error(NonZeroU64::new(code).expect("success is not an error code"))
}

impl Error {
    /// The full 64-bit return code as returned by the SDK.
    pub fn code(self) -> u64 {
        self.0.get()
    }

    /// The SDK module that produced the error.
    pub fn module(self) -> sys::E_DjiErrorModule {
        let m =
            (self.code() & sys::DJI_ERROR_MODULE_INDEX_MASK) >> sys::DJI_ERROR_MODULE_INDEX_OFFSET;
        m as sys::E_DjiErrorModule
    }

    /// The module-specific raw error code.
    pub fn raw_code(self) -> u32 {
        (self.code() & u64::from(sys::DJI_ERROR_RAW_CODE_MASK)) as u32
    }

    /// Whether this is the given well-known code, e.g.
    /// `err.is(sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_TIMEOUT)`.
    // `DjiErrorCode` is `c_ulong` on 64-bit targets but `c_ulonglong` on armv7.
    #[allow(clippy::useless_conversion)]
    pub fn is(self, code: sys::DjiErrorCode) -> bool {
        self.code() == u64::from(code)
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Error")
            .field("code", &format_args!("{:#x}", self.code()))
            .field("module", &self.module())
            .field("raw_code", &format_args!("{:#x}", self.raw_code()))
            .finish()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "PSDK error {:#x} (module {}, raw code {:#x})",
            self.code(),
            self.module(),
            self.raw_code()
        )
    }
}

impl core::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_module_and_raw_code() {
        let code = sys::DjiErrorCode_DJI_ERROR_GIMBAL_MODULE_CODE_NON_CONTROL_AUTHORITY;
        let err = check(code as _).unwrap_err();
        assert_eq!(err.module(), sys::E_DjiErrorModule_DJI_ERROR_MODULE_GIMBAL);
        assert!(err.is(code));
        assert_eq!(
            err.raw_code(),
            sys::E_DjiErrorGimbalModuleRawCode_DJI_ERROR_GIMBAL_MODULE_RAW_CODE_NON_CONTROL_AUTHORITY
        );
    }

    #[test]
    fn timeout_is_system_module() {
        let err = check(sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_TIMEOUT as _).unwrap_err();
        assert_eq!(err.module(), sys::E_DjiErrorModule_DJI_ERROR_MODULE_SYSTEM);
    }
}
