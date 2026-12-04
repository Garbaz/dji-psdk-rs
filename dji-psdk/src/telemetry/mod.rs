//! Aircraft telemetry: PSDK's data subscription module (`DjiFcSubscription_*`).
//!
//! Each topic is a type in [`topic`]; its data is the matching struct from
//! [`sys`].
//!
//! ```no_run
//! # fn run(psdk: dji_psdk::Psdk) -> dji_psdk::Result<()> {
//! use dji_psdk::telemetry::{Frequency, topic};
//!
//! let telemetry = psdk.telemetry()?;
//!
//! // Pushed by PSDK, on its own thread:
//! telemetry.subscribe_with::<topic::Quaternion>(Frequency::Hz50, |q, _timestamp| {
//!     let (w, x, y, z) = (q.q0, q.q1, q.q2, q.q3);
//!     println!("attitude: {w} {x} {y} {z}");
//! })?;
//!
//! // Polled:
//! telemetry.subscribe::<topic::GpsPosition>(Frequency::Hz1)?;
//! let (position, _timestamp) = telemetry.latest::<topic::GpsPosition>()?;
//! # Ok(()) }
//! ```
//!
//! # Rules from PSDK
//!
//! - Topics must be unsubscribed in the order they were subscribed (first
//!   in, first out). [`Telemetry::unsubscribe`] returns PSDK's error
//!   otherwise. Dropping the [`Telemetry`] handle unsubscribes everything.
//! - Topics subscribed at the same frequency share a 242-byte budget, and at
//!   most 4 different frequencies can be in use (DJI's tutorial).
//! - Callbacks run on PSDK's internal thread and must not block: PSDK warns
//!   that this slows the whole SDK down up to losing the connection. Hand
//!   data to your own threads, e.g. through a channel.
//!
//! Data structs are `#[repr(C, packed)]`; copy fields out (`{ q.q0 }` or a
//! `let` binding) instead of taking references to them.

mod topics;

use core::cell::Cell;
use core::marker::PhantomData;
use core::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::ffi::{Code, ffi_guard};
use crate::{Error, Result, check, sys};

/// The topic types.
pub mod topic {
    pub use super::topics::*;
}

/// A telemetry topic. Implemented by the types in [`topic`] only.
pub trait Topic: topics::sealed::Sealed + 'static {
    /// The topic's data, a plain-data struct from [`sys`].
    type Data: Copy + Send + 'static;
}

/// When the aircraft sent a value (`T_DjiDataTimestamp`: milliseconds and
/// microseconds since the flight controller powered on).
pub type Timestamp = sys::T_DjiDataTimestamp;

/// How often PSDK delivers a topic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Frequency {
    Hz1,
    Hz5,
    Hz10,
    Hz50,
    Hz100,
    Hz200,
    Hz400,
}

impl Frequency {
    fn to_sys(self) -> sys::E_DjiDataSubscriptionTopicFreq {
        match self {
            Frequency::Hz1 => sys::E_DjiDataSubscriptionTopicFreq_DJI_DATA_SUBSCRIPTION_TOPIC_1_HZ,
            Frequency::Hz5 => sys::E_DjiDataSubscriptionTopicFreq_DJI_DATA_SUBSCRIPTION_TOPIC_5_HZ,
            Frequency::Hz10 => {
                sys::E_DjiDataSubscriptionTopicFreq_DJI_DATA_SUBSCRIPTION_TOPIC_10_HZ
            }
            Frequency::Hz50 => {
                sys::E_DjiDataSubscriptionTopicFreq_DJI_DATA_SUBSCRIPTION_TOPIC_50_HZ
            }
            Frequency::Hz100 => {
                sys::E_DjiDataSubscriptionTopicFreq_DJI_DATA_SUBSCRIPTION_TOPIC_100_HZ
            }
            Frequency::Hz200 => {
                sys::E_DjiDataSubscriptionTopicFreq_DJI_DATA_SUBSCRIPTION_TOPIC_200_HZ
            }
            Frequency::Hz400 => {
                sys::E_DjiDataSubscriptionTopicFreq_DJI_DATA_SUBSCRIPTION_TOPIC_400_HZ
            }
        }
    }
}

/// A callback as stored per topic: raw bytes in, decoding done inside.
pub(crate) type RawCallback = dyn Fn(&[u8], Timestamp) + Send + Sync;

/// The telemetry module, open for as long as this handle lives.
///
/// There is at most one handle at a time ([`Error::InUse`] otherwise). It is
/// `Send` but not `Sync`: PSDK does not document whether one module may be
/// used from several threads at once, so wrap it in a `Mutex` to share it.
/// Dropping it closes the module (`DjiFcSubscription_DeInit`), which ends
/// all subscriptions.
#[derive(Debug)]
pub struct Telemetry {
    _not_sync: PhantomData<Cell<()>>,
}

static IN_USE: AtomicBool = AtomicBool::new(false);

impl Telemetry {
    /// Called by `Psdk` and `PsdkSetup`, which prove that PSDK is
    /// initialized.
    #[doc(alias = "DjiFcSubscription_Init")]
    pub(crate) fn open() -> Result<Self> {
        if IN_USE.swap(true, Ordering::SeqCst) {
            return Err(Error::InUse("telemetry"));
        }
        // SAFETY: PSDK is initialized.
        if let Err(e) = check(unsafe { sys::DjiFcSubscription_Init() }) {
            IN_USE.store(false, Ordering::SeqCst);
            return Err(e);
        }
        Ok(Self {
            _not_sync: PhantomData,
        })
    }

    /// Subscribes to `T` for polling with [`latest`](Self::latest).
    #[doc(alias = "DjiFcSubscription_SubscribeTopic")]
    pub fn subscribe<T: Topic>(&self, frequency: Frequency) -> Result<()> {
        self.subscribe_inner::<T>(frequency, None)
    }

    /// Subscribes to `T` and calls `callback` with every value.
    ///
    /// The callback runs on PSDK's thread and must not block (see the
    /// [module docs](self)). It can still be running briefly after
    /// [`unsubscribe`](Self::unsubscribe) returns or the handle is dropped.
    #[doc(alias = "DjiFcSubscription_SubscribeTopic")]
    pub fn subscribe_with<T: Topic>(
        &self,
        frequency: Frequency,
        callback: impl Fn(&T::Data, Timestamp) + Send + Sync + 'static,
    ) -> Result<()> {
        let raw: Arc<RawCallback> =
            Arc::new(
                move |bytes: &[u8], timestamp| match decode::<T::Data>(bytes) {
                    Some(data) => callback(&data, timestamp),
                    None => log::warn!(
                        "telemetry topic {}: got {} bytes, expected {}",
                        T::NAME,
                        bytes.len(),
                        core::mem::size_of::<T::Data>()
                    ),
                },
            );
        self.subscribe_inner::<T>(frequency, Some(raw))
    }

    fn subscribe_inner<T: Topic>(
        &self,
        frequency: Frequency,
        callback: Option<Arc<RawCallback>>,
    ) -> Result<()> {
        let state = T::state();
        // PSDK accepts a topic several times (at different frequencies), but
        // unsubscribes by topic only; one subscription per topic keeps that
        // unambiguous.
        if state.subscribed.load(Ordering::SeqCst) {
            return Err(Error::AlreadySubscribed(T::NAME));
        }
        let trampoline: sys::DjiReceiveDataOfTopicCallback = match &callback {
            Some(cb) => {
                // Installed first, so the first value is not missed.
                state.callback.set(cb.clone());
                Some(trampoline::<T>)
            }
            None => None,
        };
        // SAFETY: PSDK's telemetry module is open; the trampoline stays valid.
        let result = check(unsafe {
            sys::DjiFcSubscription_SubscribeTopic(T::ID, frequency.to_sys(), trampoline)
        });
        match result {
            Ok(()) => state.subscribed.store(true, Ordering::SeqCst),
            Err(_) => drop(state.callback.clear()),
        }
        result
    }

    /// Unsubscribes from `T`. Topics must be unsubscribed in the order they
    /// were subscribed; PSDK returns an error otherwise.
    #[doc(alias = "DjiFcSubscription_UnSubscribeTopic")]
    pub fn unsubscribe<T: Topic>(&self) -> Result<()> {
        // SAFETY: PSDK's telemetry module is open.
        check(unsafe { sys::DjiFcSubscription_UnSubscribeTopic(T::ID) })?;
        let state = T::state();
        state.subscribed.store(false, Ordering::SeqCst);
        drop(state.callback.clear());
        Ok(())
    }

    /// The latest value of `T`, which must be subscribed (with or without a
    /// callback).
    #[doc(alias = "DjiFcSubscription_GetLatestValueOfTopic")]
    pub fn latest<T: Topic>(&self) -> Result<(T::Data, Timestamp)> {
        let size = u16::try_from(core::mem::size_of::<T::Data>()).expect("topic data fits u16");
        let mut data = core::mem::MaybeUninit::<T::Data>::zeroed();
        let mut timestamp = Timestamp::default();
        // SAFETY: the buffer is `size` bytes; PSDK fails rather than write a
        // different size.
        check(unsafe {
            sys::DjiFcSubscription_GetLatestValueOfTopic(
                T::ID,
                data.as_mut_ptr().cast(),
                size,
                &mut timestamp,
            )
        })?;
        // SAFETY: zeroed is a valid value of the plain-data type, and PSDK
        // wrote either nothing or a whole value.
        Ok((unsafe { data.assume_init() }, timestamp))
    }
}

impl Drop for Telemetry {
    #[doc(alias = "DjiFcSubscription_DeInit")]
    fn drop(&mut self) {
        // SAFETY: PSDK's telemetry module is open.
        if let Err(e) = check(unsafe { sys::DjiFcSubscription_DeInit() }) {
            log::warn!("closing the telemetry module failed: {e}");
        }
        topics::for_each_state(|state| {
            state.subscribed.store(false, Ordering::SeqCst);
            drop(state.callback.clear());
        });
        IN_USE.store(false, Ordering::SeqCst);
    }
}

/// Reads a `D` from exactly `size_of::<D>()` bytes.
fn decode<D: Copy>(bytes: &[u8]) -> Option<D> {
    (bytes.len() == core::mem::size_of::<D>()).then(|| {
        // SAFETY: `D` is a topic data type, which is plain data (any bit
        // pattern is valid; checked by the tests in `topics`), and `bytes`
        // has its size. `read_unaligned` copes with any alignment.
        unsafe { bytes.as_ptr().cast::<D>().read_unaligned() }
    })
}

unsafe extern "C" fn trampoline<T: Topic>(
    data: *const u8,
    size: u16,
    timestamp: *const Timestamp,
) -> Code {
    ffi_guard(T::NAME, || {
        if data.is_null() {
            return Ok(());
        }
        // SAFETY: PSDK passes `size` readable bytes and a valid timestamp
        // (or null).
        let bytes = unsafe { core::slice::from_raw_parts(data, size.into()) };
        let timestamp = unsafe { timestamp.as_ref() }.copied().unwrap_or_default();
        T::state().callback.call(|f| f(bytes, timestamp));
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[test]
    fn decode_checks_the_size() {
        let q = decode::<sys::T_DjiFcSubscriptionQuaternion>(&[0u8; 16]).unwrap();
        assert_eq!({ q.q0 }, 0.0);
        assert!(decode::<sys::T_DjiFcSubscriptionQuaternion>(&[0u8; 15]).is_none());
        // Unaligned input.
        let bytes = [0u8; 17];
        assert!(decode::<sys::T_DjiFcSubscriptionQuaternion>(&bytes[1..]).is_some());
    }

    /// Calls the trampoline the way PSDK would, without PSDK.
    #[test]
    fn trampoline_decodes_and_calls_the_callback() {
        type T = topic::Quaternion;
        static GOT: Mutex<Vec<(f32, u32)>> = Mutex::new(Vec::new());
        let raw: Arc<RawCallback> = Arc::new(|bytes, ts| {
            let q = decode::<sys::T_DjiFcSubscriptionQuaternion>(bytes).unwrap();
            GOT.lock().unwrap().push(({ q.q1 }, ts.millisecond));
        });
        <T as topics::sealed::Sealed>::state().callback.set(raw);

        let mut bytes = [0u8; 16];
        bytes[4..8].copy_from_slice(&1.5f32.to_ne_bytes());
        let ts = Timestamp {
            millisecond: 7,
            microsecond: 0,
        };
        let code = unsafe { trampoline::<T>(bytes.as_ptr(), 16, &ts) };
        assert_eq!(code, 0);
        // No callback for null data or without a subscriber.
        assert_eq!(unsafe { trampoline::<T>(core::ptr::null(), 0, &ts) }, 0);
        <T as topics::sealed::Sealed>::state().callback.clear();
        assert_eq!(unsafe { trampoline::<T>(bytes.as_ptr(), 16, &ts) }, 0);

        assert_eq!(*GOT.lock().unwrap(), vec![(1.5, 7)]);
    }

    #[test]
    fn frequencies_map_to_distinct_values() {
        use Frequency::*;
        let all = [Hz1, Hz5, Hz10, Hz50, Hz100, Hz200, Hz400].map(Frequency::to_sys);
        let mut sorted = all.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 7);
    }
}
