//! For module crates: running Rust code that PSDK calls.
//!
//! PSDK calls its modules' callbacks through plain C function pointers. A
//! module crate implements them as `unsafe extern "C"` trampolines, which
//! follow these rules:
//!
//! - **Every trampoline runs its body in [`guard`].** It disables thread
//!   cancellation while Rust code runs, and turns a panic into an error code
//!   instead of unwinding into C. Nothing checks this. Without it, a
//!   trampoline is unsound if its thread is cancelled or the code panics.
//! - **Closures live in a static [`CallbackSlot`], one per PSDK callback.**
//!   PSDK's callbacks have no user-data pointer, so a closure cannot be
//!   registered with the callback.
//! - **Callbacks run on PSDK's threads.** Closures are therefore
//!   `Fn + Send + Sync + 'static`, and must not block, as that holds up
//!   PSDK.
//!
//! ```
//! use dji_psdk::ffi::{CallbackSlot, Code, guard};
//!
//! static ON_EVENT: CallbackSlot<dyn Fn(u32) + Send + Sync> = CallbackSlot::new();
//!
//! // Registered with PSDK as the callback.
//! unsafe extern "C" fn on_event(value: u32) -> Code {
//!     guard("on_event", || {
//!         ON_EVENT.call(|f| f(value));
//!         Ok(())
//!     })
//! }
//! ```

pub use crate::callback::CallbackSlot;

/// A raw PSDK return code, as trampolines return it.
///
/// [`ReturnCode`](crate::ReturnCode) is the checked form.
pub type Code = crate::sys::T_DjiReturnCode;

/// Return codes for trampolines, from PSDK's system module.
// `DjiErrorCode` is `c_ulong` on 64-bit targets but `c_ulonglong` on armv7.
#[allow(clippy::unnecessary_cast)]
pub mod code {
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

/// A guard that disables cancellation of the current thread until it is
/// dropped.
///
/// Neither disabling nor restoring is a cancellation point. Under Miri,
/// which cannot call C, the guard does nothing.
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

/// Runs `f` as the body of a trampoline.
///
/// `f` runs with thread cancellation disabled, and a panic in it is logged
/// and turned into [`code::SYSTEM_ERROR`] instead of unwinding into C. A
/// cancellation requested meanwhile takes effect at the thread's next
/// cancellation point in C. `what` names the operation in log messages.
///
/// Returns [`code::SUCCESS`] for `Ok(())` and `code` for `Err(code)`.
pub fn guard(what: &str, f: impl FnOnce() -> Result<(), Code>) -> Code {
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

    /// A panic in Rust code called from C never unwinds into C.
    #[test]
    fn guard_turns_panics_into_system_error() {
        let code = guard("test", || panic!("boom"));
        assert_eq!(code, code::SYSTEM_ERROR);
    }
}
