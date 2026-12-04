use core::fmt;
use core::num::NonZeroU64;

use crate::sys;

/// Result type of the safe wrappers.
pub type Result<T, E = Error> = core::result::Result<T, E>;

/// Errors of the safe API.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// PSDK returned a non-success code.
    Psdk(ReturnCode),
    /// PSDK was already initialized in this process. PSDK keeps global state
    /// and cannot be torn down reliably, so it is initialized at most once
    /// per process, also if that attempt failed.
    AlreadyInitialized,
    /// The named PSDK module is already in use. PSDK modules are global, so
    /// there is at most one handle per module at a time.
    InUse(&'static str),
    /// The named telemetry topic is already subscribed. One subscription per
    /// topic keeps unsubscribing unambiguous, as PSDK unsubscribes by topic.
    AlreadySubscribed(&'static str),
    /// An argument does not fit PSDK's limits, e.g. a string that is longer
    /// than PSDK's buffer for it.
    InvalidArgument(String),
}

impl Error {
    /// Whether this is the given PSDK code, e.g.
    /// `err.is(sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_TIMEOUT)`.
    pub fn is(&self, code: sys::DjiErrorCode) -> bool {
        matches!(self, Error::Psdk(c) if c.is(code))
    }

    /// The PSDK return code, if PSDK reported this error.
    pub fn return_code(&self) -> Option<ReturnCode> {
        match self {
            Error::Psdk(c) => Some(*c),
            _ => None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Psdk(code) => code.fmt(f),
            Error::AlreadyInitialized => {
                f.write_str("PSDK was already initialized in this process")
            }
            Error::InUse(module) => write!(f, "the PSDK {module} module is already in use"),
            Error::AlreadySubscribed(topic) => write!(f, "topic {topic} is already subscribed"),
            Error::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
        }
    }
}

impl core::error::Error for Error {}

impl From<ReturnCode> for Error {
    fn from(code: ReturnCode) -> Self {
        Error::Psdk(code)
    }
}

/// A non-success PSDK return code (`T_DjiReturnCode`).
///
/// PSDK codes are 64 bit: bits 32..40 hold the module (`E_DjiErrorModule`),
/// the low 32 bits hold a module-specific raw code.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReturnCode(NonZeroU64);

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
        Some(code) => Err(Error::Psdk(ReturnCode(code))),
    }
}

impl ReturnCode {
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

    /// Whether this is the given well-known code.
    // `DjiErrorCode` is `c_ulong` on 64-bit targets but `c_ulonglong` on armv7.
    #[allow(clippy::useless_conversion)]
    pub fn is(self, code: sys::DjiErrorCode) -> bool {
        self.code() == u64::from(code)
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

impl fmt::Display for ReturnCode {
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

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn timeout_is_system_module() {
        let err = check(sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_TIMEOUT as _).unwrap_err();
        assert_eq!(
            err.return_code().unwrap().module(),
            sys::E_DjiErrorModule_DJI_ERROR_MODULE_SYSTEM
        );
    }

    #[test]
    fn own_errors_are_not_psdk_codes() {
        assert_eq!(Error::AlreadyInitialized.return_code(), None);
        assert!(!Error::InUse("telemetry").is(0));
        assert_eq!(
            Error::InUse("telemetry").to_string(),
            "the PSDK telemetry module is already in use"
        );
    }
}
