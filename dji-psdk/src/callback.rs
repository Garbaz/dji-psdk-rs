//! Storage for Rust closures that PSDK calls back.
//!
//! PSDK's callbacks are plain function pointers without a user-data
//! argument, so a closure cannot travel with the registration. Instead, each
//! PSDK callback gets a static [`CallbackSlot`] and an `extern "C"`
//! trampoline that calls whatever closure the slot currently holds.
//!
//! The slot holds the closure in an `Arc`. A call clones the `Arc` under the
//! lock and runs the closure after releasing it, so
//!
//! - replacing or clearing the closure never frees one that is still
//!   running (no use-after-free),
//! - a closure may replace or clear its own slot, or call PSDK functions
//!   that do, without deadlocking,
//! - a closure that is being replaced is dropped outside the lock, so its
//!   `Drop` may touch the slot too.
//!
//! The price: right after [`replace`](CallbackSlot::replace) or
//! [`clear`](CallbackSlot::clear) returns, a call that had already taken the
//! old closure may still be running. Closures are `'static`, so that is
//! never unsound, only something the public APIs built on this document.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// A slot for the closure behind one PSDK callback.
///
/// `F` is a closure trait object such as `dyn Fn(&Data) + Send + Sync`. A
/// trampoline calls the closure with [`call`](Self::call). See the
/// [`ffi`](crate::ffi) module for an example.
///
/// The slot's lock is not held while the closure runs, so a closure can
/// replace or clear its own slot. Right after [`replace`](Self::replace) or
/// [`clear`](Self::clear) returns, a call that started earlier may still be
/// running the old closure.
pub struct CallbackSlot<F: ?Sized> {
    current: Mutex<Option<Arc<F>>>,
}

impl<F: ?Sized> Default for CallbackSlot<F> {
    fn default() -> Self {
        Self::new()
    }
}

impl<F: ?Sized> core::fmt::Debug for CallbackSlot<F> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("CallbackSlot")
            .field("set", &self.lock().is_some())
            .finish()
    }
}

impl<F: ?Sized> CallbackSlot<F> {
    /// Creates an empty slot.
    pub const fn new() -> Self {
        Self {
            current: Mutex::new(None),
        }
    }

    /// Puts `f` into the slot, or empties it for `None`, and returns the
    /// previous closure.
    ///
    /// The lock is released before this returns, so the returned closure's
    /// `Drop` may use the slot.
    pub fn replace(&self, f: Option<Arc<F>>) -> Option<Arc<F>> {
        std::mem::replace(&mut *self.lock(), f)
    }

    /// Puts `f` into the slot and returns the previous closure.
    pub fn set(&self, f: Arc<F>) -> Option<Arc<F>> {
        self.replace(Some(f))
    }

    /// Empties the slot and returns the closure it held.
    pub fn clear(&self) -> Option<Arc<F>> {
        self.replace(None)
    }

    /// Calls `call` with the closure and returns its result, or `None` if
    /// the slot is empty.
    ///
    /// The lock is not held during the call.
    pub fn call<R>(&self, call: impl FnOnce(&F) -> R) -> Option<R> {
        let current = self.lock().clone();
        current.map(|f| call(&f))
    }

    fn lock(&self) -> MutexGuard<'_, Option<Arc<F>>> {
        // Only an `Arc` is cloned or swapped while the lock is held, which
        // cannot panic, so the lock is never poisoned. Recover regardless.
        self.current.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    use std::sync::{Barrier, mpsc};
    use std::thread;
    use std::time::Duration;

    use super::*;

    type Cb = dyn Fn() -> usize + Send + Sync;

    /// Runs `f` on another thread and fails if it does not finish in time,
    /// so a deadlock fails the test instead of hanging it.
    fn finishes(f: impl FnOnce() + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            f();
            tx.send(()).unwrap();
        });
        rx.recv_timeout(Duration::from_secs(10))
            .expect("deadlocked or panicked");
    }

    /// The lock is not held while the closure runs, so a closure (or PSDK code
    /// it calls) can change its own slot without deadlocking.
    #[test]
    fn closure_can_clear_and_replace_its_own_slot() {
        static SLOT: CallbackSlot<Cb> = CallbackSlot::new();
        finishes(|| {
            SLOT.set(Arc::new(|| {
                SLOT.set(Arc::new(|| {
                    SLOT.clear();
                    2
                }));
                1
            }));
            assert_eq!(SLOT.call(|f| f()), Some(1));
            assert_eq!(SLOT.call(|f| f()), Some(2));
            assert_eq!(SLOT.call(|f| f()), None);
        });
    }

    /// A replaced closure is dropped after the lock is released, so its `Drop`
    /// can use the slot.
    #[test]
    fn replaced_closure_is_dropped_outside_the_lock() {
        static SLOT: CallbackSlot<Cb> = CallbackSlot::new();
        struct TouchesSlotOnDrop;
        impl Drop for TouchesSlotOnDrop {
            fn drop(&mut self) {
                SLOT.call(|f| f());
                SLOT.clear();
            }
        }
        finishes(|| {
            let guard = TouchesSlotOnDrop;
            SLOT.set(Arc::new(move || {
                let _ = &guard;
                0
            }));
            // Drops the first closure, whose capture touches the slot.
            SLOT.set(Arc::new(|| 1));
            assert_eq!(SLOT.call(|f| f()), None);
        });
    }

    /// A call that is running keeps its closure alive after `clear`, as the
    /// module docs promise (and APIs built on the slot document).
    #[test]
    fn running_closure_stays_alive_after_clear() {
        static SLOT: CallbackSlot<Cb> = CallbackSlot::new();
        static DROPPED: AtomicBool = AtomicBool::new(false);
        struct Flag;
        impl Drop for Flag {
            fn drop(&mut self) {
                DROPPED.store(true, SeqCst);
            }
        }

        finishes(|| {
            let entered = Arc::new(Barrier::new(2));
            let release = Arc::new(Barrier::new(2));
            let (e, r) = (entered.clone(), release.clone());
            let flag = Flag;
            SLOT.set(Arc::new(move || {
                let _ = &flag;
                e.wait();
                r.wait();
                7
            }));
            let caller = thread::spawn(|| SLOT.call(|f| f()));

            entered.wait();
            drop(SLOT.clear());
            // The call in progress still holds the closure.
            assert!(!DROPPED.load(SeqCst));
            release.wait();
            assert_eq!(caller.join().unwrap(), Some(7));
            assert!(DROPPED.load(SeqCst));
        });
    }
}
