//! The objects behind the handles that PSDK holds between calls.

use core::ffi::c_void;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use slab::Slab;

use crate::ffi::{Code, code};

/// Open objects that PSDK refers to by handle, such as serial ports and
/// files.
///
/// A handle that is not open finds nothing. An object closed during a call
/// is dropped when the call returns. Keys are reused, so a handle used after
/// closing can reach an object opened later.
// A handle is a key, not a pointer: PSDK documents nothing about when it may
// use a handle, and its link task reads a UART handle while PSDK closes and
// reopens the port. A reused key is a wrong-object error, as with a C
// implementation's reused file descriptors, not a memory error. mio
// documents a slab behind its tokens for the same purpose. All handle kinds
// use it, as files and I2C buses (one per device address) have no fixed
// number that static slots could cover.
pub(super) struct Handles<T>(Mutex<Slab<Arc<T>>>);

impl<T> Handles<T> {
    pub const fn new() -> Self {
        Self(Mutex::new(Slab::new()))
    }

    fn slab(&self) -> MutexGuard<'_, Slab<Arc<T>>> {
        // The slab is only changed by single calls that cannot panic midway.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Stores `value` and returns its handle for PSDK, which is never null.
    pub fn open(&self, value: T) -> *mut c_void {
        let key = self.slab().insert(Arc::new(value));
        core::ptr::without_provenance_mut(key + 1)
    }

    /// Returns the object behind handle `h`.
    ///
    /// # Errors
    ///
    /// `INVALID_PARAMETER` if `h` is not open.
    pub fn get(&self, h: *mut c_void) -> Result<Arc<T>, Code> {
        let key = h.addr().checked_sub(1).ok_or(code::INVALID_PARAMETER)?;
        self.slab().get(key).cloned().ok_or(code::INVALID_PARAMETER)
    }

    /// Closes handle `h`. The object is dropped once no call uses it.
    ///
    /// # Errors
    ///
    /// `INVALID_PARAMETER` if `h` is not open.
    pub fn close(&self, h: *mut c_void) -> Result<(), Code> {
        let key = h.addr().checked_sub(1).ok_or(code::INVALID_PARAMETER)?;
        let value = self.slab().try_remove(key);
        // Dropped after the lock is released, as closing may take a while.
        // A call still running keeps the object open until it returns, so
        // reopening it at once can fail, such as an exclusively opened
        // serial port with EBUSY. PSDK retries opening the UART.
        value.map(drop).ok_or(code::INVALID_PARAMETER)
    }
}

#[cfg(test)]
mod tests {
    use core::ptr;

    use super::*;

    /// PSDK uses handles after closing them. A closed handle and the null
    /// handle, which no open object has, find nothing.
    #[test]
    fn closed_handles_find_nothing() {
        let handles = Handles::new();
        let h = handles.open(String::from("port"));
        assert!(!h.is_null());

        handles.close(h).unwrap();
        assert_eq!(handles.get(h).unwrap_err(), code::INVALID_PARAMETER);
        assert_eq!(handles.close(h).unwrap_err(), code::INVALID_PARAMETER);
        assert_eq!(
            handles.get(ptr::null_mut()).unwrap_err(),
            code::INVALID_PARAMETER
        );
    }
}
