use core::fmt;
use core::num::NonZeroU64;

use crate::sys;

/// A specialized [`Result`](core::result::Result) type for PSDK operations.
pub type Result<T, E = Error> = core::result::Result<T, E>;

/// An error from PSDK or from this crate's checks.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// PSDK returned an error code.
    #[error(transparent)]
    Psdk(#[from] ReturnCode),
    /// PSDK was already initialized in this process, possibly without
    /// success. PSDK cannot be shut down, so it is initialized at most once
    /// per process.
    #[error("PSDK was already initialized in this process")]
    AlreadyInitialized,
    /// An argument does not fit PSDK's limits, such as a string that is
    /// longer than PSDK's field for it.
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
}

impl Error {
    /// Returns `true` if PSDK reported `code`, one of the
    /// `sys::DjiErrorCode_*` constants.
    ///
    /// # Examples
    ///
    /// ```
    /// use dji_psdk::{Error, sys};
    ///
    /// fn is_timeout(err: &Error) -> bool {
    ///     err.is(sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_TIMEOUT)
    /// }
    /// ```
    pub fn is(&self, code: sys::DjiErrorCode) -> bool {
        matches!(self, Error::Psdk(c) if c.is(code))
    }

    /// Returns PSDK's return code, if PSDK reported this error.
    pub fn return_code(&self) -> Option<ReturnCode> {
        match self {
            Error::Psdk(c) => Some(*c),
            _ => None,
        }
    }
}

/// A PSDK return code other than success ([`sys::T_DjiReturnCode`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReturnCode(NonZeroU64);

/// Returns `Ok(())` for PSDK's success code.
///
/// # Errors
///
/// Returns [`Error::Psdk`] for any other code.
///
/// # Examples
///
/// ```
/// use dji_psdk::{check, sys};
/// assert!(check(sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_SUCCESS as _).is_ok());
/// ```
#[inline]
pub fn check(code: sys::T_DjiReturnCode) -> Result<()> {
    // PSDK's success code is 0, so any other code is a `ReturnCode`.
    const _: () = assert!(sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_SUCCESS == 0);
    match NonZeroU64::new(code) {
        None => Ok(()),
        Some(code) => Err(Error::Psdk(ReturnCode(code))),
    }
}

impl ReturnCode {
    /// Returns the code as PSDK returned it.
    pub fn code(self) -> u64 {
        self.0.get()
    }

    /// Returns the PSDK module that reported the error.
    pub fn module(self) -> sys::E_DjiErrorModule {
        // PSDK composes codes from the module index and a raw code, with
        // the masks and offset from its `dji_error.h`.
        let m =
            (self.code() & sys::DJI_ERROR_MODULE_INDEX_MASK) >> sys::DJI_ERROR_MODULE_INDEX_OFFSET;
        m as sys::E_DjiErrorModule
    }

    /// Returns the module-specific part of the code.
    pub fn raw_code(self) -> u32 {
        (self.code() & u64::from(sys::DJI_ERROR_RAW_CODE_MASK)) as u32
    }

    /// Returns `true` if this is `code`, one of the `sys::DjiErrorCode_*`
    /// constants.
    // `DjiErrorCode` is `c_ulong` on 64-bit targets but `c_ulonglong` on armv7.
    #[allow(clippy::useless_conversion)]
    pub fn is(self, code: sys::DjiErrorCode) -> bool {
        self.code() == u64::from(code)
    }

    /// Returns DJI's description of the code, if PSDK has one.
    ///
    /// # Examples
    ///
    /// ```
    /// use dji_psdk::{check, sys};
    ///
    /// let err = check(sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_TIMEOUT as _).unwrap_err();
    /// assert_eq!(err.return_code().unwrap().description(), Some("Execution timeout."));
    /// ```
    pub fn description(self) -> Option<&'static str> {
        self.error_object().map(|o| o.description)
    }

    /// Returns DJI's suggestion on what to do about the error, if PSDK has
    /// one. It is DJI's text as is, which can span several lines.
    pub fn suggestion(self) -> Option<&'static str> {
        self.error_object()?.suggestion
    }

    /// Returns PSDK's entry for the code in [`sys::DJI_ERROR_OBJECTS`].
    fn error_object(self) -> Option<&'static sys::ErrorObject> {
        sys::DJI_ERROR_OBJECTS
            .iter()
            .find(|o| o.code == self.code())
    }
}

impl fmt::Debug for ReturnCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReturnCode")
            .field("code", &format_args!("{:#x}", self.code()))
            .field("module", &self.module())
            .field("raw_code", &format_args!("{:#x}", self.raw_code()))
            .finish()
    }
}

impl core::error::Error for ReturnCode {}

/// Shows DJI's [description](ReturnCode::description) and the code, or the
/// code's parts if PSDK has no description.
impl fmt::Display for ReturnCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.description() {
            Some(description) => write!(f, "{description} (PSDK error {:#x})", self.code()),
            None => write!(
                f,
                "PSDK error {:#x} (module {}, raw code {:#x})",
                self.code(),
                self.module(),
                self.raw_code()
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `module` and `raw_code` decode PSDK's codes the way PSDK composes them
    /// (module index and raw code, from separate constants in its headers).
    #[test]
    fn decodes_module_and_raw_code() {
        let code = sys::DjiErrorCode_DJI_ERROR_GIMBAL_MODULE_CODE_NON_CONTROL_AUTHORITY;
        let err = check(code as _).unwrap_err();
        assert!(err.is(code));
        let rc = err.return_code().unwrap();
        assert_eq!(rc.module(), sys::E_DjiErrorModule_DJI_ERROR_MODULE_GIMBAL);
        assert_eq!(
            rc.raw_code(),
            sys::E_DjiErrorGimbalModuleRawCode_DJI_ERROR_GIMBAL_MODULE_RAW_CODE_NON_CONTROL_AUTHORITY
        );
    }

    /// `Display` shows DJI's description for a code in PSDK's table, and the
    /// code's parts for one that is not.
    #[test]
    fn display_uses_djis_description() {
        let known = sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_NOT_FOUND;
        let err = check(known as _).unwrap_err();
        assert_eq!(
            err.to_string(),
            "Parameters are not found. (PSDK error 0x100)"
        );

        let unknown = check(0xffff).unwrap_err();
        assert_eq!(unknown.return_code().unwrap().description(), None);
        assert_eq!(
            unknown.to_string(),
            "PSDK error 0xffff (module 0, raw code 0xffff)"
        );
    }
}
