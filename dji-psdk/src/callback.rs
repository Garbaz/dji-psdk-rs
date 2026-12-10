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

/// The closure PSDK calls for one particular callback, if any.
///
/// `F` is a closure trait object such as `dyn Fn(&Data) + Send + Sync`.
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
    /// An empty slot. `const`, so it can initialize a `static`.
    pub const fn new() -> Self {
        Self {
            current: Mutex::new(None),
        }
    }

    /// Installs `f` (or nothing) and returns the previous closure. The lock
    /// is released before this returns, so dropping the returned closure
    /// cannot deadlock, whatever its `Drop` does.
    pub fn replace(&self, f: Option<Arc<F>>) -> Option<Arc<F>> {
        std::mem::replace(&mut *self.lock(), f)
    }

    /// Installs `f` and returns the previous closure.
    pub fn set(&self, f: Arc<F>) -> Option<Arc<F>> {
        self.replace(Some(f))
    }

    /// Removes the closure and returns it.
    pub fn clear(&self) -> Option<Arc<F>> {
        self.replace(None)
    }

    /// Calls `call` with the current closure, if there is one. The lock is
    /// not held during the call.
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
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
    use std::sync::{Barrier, mpsc};
    use std::thread;
    use std::time::Duration;

    use super::*;
    use crate::ffi::{code, guard};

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

    #[test]
    fn empty_slot_calls_nothing() {
        let slot = CallbackSlot::<Cb>::new();
        assert_eq!(slot.call(|f| f()), None);
        assert!(slot.clear().is_none());
    }

    #[test]
    fn set_replace_and_clear_return_the_previous_closure() {
        let slot = CallbackSlot::<Cb>::new();
        assert!(slot.set(Arc::new(|| 1)).is_none());
        assert_eq!(slot.call(|f| f()), Some(1));
        let old = slot.set(Arc::new(|| 2)).unwrap();
        assert_eq!(old(), 1);
        assert_eq!(slot.call(|f| f()), Some(2));
        assert_eq!(slot.clear().unwrap()(), 2);
        assert_eq!(slot.call(|f| f()), None);
    }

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

    #[test]
    fn concurrent_calls_and_replacements() {
        static SLOT: CallbackSlot<Cb> = CallbackSlot::new();
        static CREATED: AtomicUsize = AtomicUsize::new(0);
        static DROPPED: AtomicUsize = AtomicUsize::new(0);

        /// Captured by every closure; a call through a dropped closure
        /// would see `alive == false`.
        struct Tracked {
            alive: bool,
        }
        impl Tracked {
            fn new() -> Self {
                CREATED.fetch_add(1, SeqCst);
                Tracked { alive: true }
            }
        }
        impl Drop for Tracked {
            fn drop(&mut self) {
                assert!(self.alive, "dropped twice");
                self.alive = false;
                DROPPED.fetch_add(1, SeqCst);
            }
        }
        fn closure(id: usize) -> Arc<Cb> {
            let t = Tracked::new();
            Arc::new(move || {
                assert!(t.alive);
                id
            })
        }

        let (callers, calls, swaps) = if cfg!(miri) {
            (2, 20, 20)
        } else {
            (4, 20_000, 20_000)
        };
        let threads: Vec<_> = (0..callers)
            .map(|_| {
                thread::spawn(move || {
                    let mut seen = 0;
                    for _ in 0..calls {
                        if SLOT.call(|f| f()).is_some() {
                            seen += 1;
                        }
                    }
                    seen
                })
            })
            .collect();
        for i in 0..swaps {
            if i % 3 == 0 {
                SLOT.clear();
            } else {
                SLOT.set(closure(i));
            }
        }
        for t in threads {
            t.join().unwrap();
        }
        SLOT.clear();
        assert_eq!(CREATED.load(SeqCst), DROPPED.load(SeqCst));
    }

    #[test]
    fn panicking_closure_leaves_the_slot_usable() {
        static SLOT: CallbackSlot<Cb> = CallbackSlot::new();
        SLOT.set(Arc::new(|| panic!("boom")));
        let code = guard("test", || {
            SLOT.call(|f| f());
            Ok(())
        });
        assert_eq!(code, code::SYSTEM_ERROR);
        SLOT.set(Arc::new(|| 3));
        assert_eq!(SLOT.call(|f| f()), Some(3));
    }
}
