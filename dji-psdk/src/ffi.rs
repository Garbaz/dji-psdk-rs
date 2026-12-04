//! Calling Rust code from PSDK: return codes and the guard every callback
//! (platform functions and module callbacks alike) runs under.
//!
//! See the [`platform`](crate::platform) module docs for why cancellation
//! is disabled while Rust code runs on a PSDK thread.

/// A PSDK return code.
pub(crate) type Code = crate::sys::T_DjiReturnCode;

// `DjiErrorCode` is `c_ulong` on 64-bit targets but `c_ulonglong` on armv7.
#[allow(clippy::unnecessary_cast)]
pub(crate) mod code {
    use super::Code;
    use crate::sys;

    pub const SUCCESS: Code = sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_SUCCESS as Code;
    pub const TIMEOUT: Code = sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_TIMEOUT as Code;
    pub const NONSUPPORT: Code = sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_NONSUPPORT as Code;
    pub const NOT_FOUND: Code = sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_NOT_FOUND as Code;
    pub const MEMORY_ALLOC_FAILED: Code =
        sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_MEMORY_ALLOC_FAILED as Code;
    pub const INVALID_PARAMETER: Code =
        sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_INVALID_PARAMETER as Code;
    pub const SYSTEM_ERROR: Code =
        sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_SYSTEM_ERROR as Code;
}

// Implemented in csrc/platform.c (the libc crate does not expose
// pthread_setcancelstate on Linux).
#[cfg(not(miri))]
unsafe extern "C" {
    fn dji_psdk_rs_cancel_disable() -> core::ffi::c_int;
    fn dji_psdk_rs_cancel_restore(old: core::ffi::c_int);
}

/// Disables cancellation of the current thread until dropped. Neither this
/// nor the restore is a cancellation point. A no-op under Miri, which
/// cannot call C.
struct NoCancel(#[cfg(not(miri))] core::ffi::c_int);

impl NoCancel {
    fn new() -> Self {
        // SAFETY: only changes the calling thread's cancel state.
        #[cfg(not(miri))]
        return Self(unsafe { dji_psdk_rs_cancel_disable() });
        #[cfg(miri)]
        return Self();
    }
}

impl Drop for NoCancel {
    fn drop(&mut self) {
        // SAFETY: restores the state saved in `new` on the same thread.
        #[cfg(not(miri))]
        unsafe {
            dji_psdk_rs_cancel_restore(self.0)
        }
    }
}

/// Runs Rust code called from PSDK: with cancellation disabled, and with
/// panics turned into `SYSTEM_ERROR` instead of unwinding into C.
/// `what` names the operation in log messages.
pub(crate) fn ffi_guard(what: &str, f: impl FnOnce() -> Result<(), Code>) -> Code {
    let _no_cancel = NoCancel::new();
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(Ok(())) => code::SUCCESS,
        Ok(Err(code)) => code,
        Err(payload) => {
            let msg = payload
                .downcast_ref::<&str>()
                .copied()
                .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
                .unwrap_or("<non-string panic>");
            log::error!("panic in {what} (called from PSDK): {msg}");
            code::SYSTEM_ERROR
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_turns_panics_into_system_error() {
        let code = ffi_guard("test", || panic!("boom"));
        assert_eq!(code, code::SYSTEM_ERROR);
    }

    #[test]
    fn guard_passes_codes_through() {
        assert_eq!(ffi_guard("test", || Ok(())), code::SUCCESS);
        assert_eq!(ffi_guard("test", || Err(code::TIMEOUT)), code::TIMEOUT);
    }
}
