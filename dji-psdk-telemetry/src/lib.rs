//! Aircraft telemetry for [`dji_psdk`]: PSDK's data subscription module
//! (`DjiFcSubscription_*`).
//!
//! Each topic is a type in [`topic`]; its data is the matching struct from
//! [`sys`].
//!
//! ```no_run
//! # fn run(psdk: dji_psdk::Psdk) -> dji_psdk_telemetry::Result<()> {
//! use dji_psdk_telemetry::{Frequency, Telemetry, topic};
//!
//! let telemetry = Telemetry::open(psdk.fc_subscription)?;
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
//! - Subscriptions form a queue: only the oldest one can end on its own
//!   ([`Telemetry::unsubscribe_oldest`]). Closing the module
//!   ([`Telemetry::close`], or dropping the handle) ends all of them.
//! - PSDK identifies topics by an ID, and from PSDK 3.13 on two topics share
//!   one: `topic::ImuAttiNaviDataWithTimestamp` (M300) and
//!   `topic::GimbalAnglesOnPosNo1`. Only one of them can be subscribed at a
//!   time; subscribing the other returns [`Error::AlreadySubscribed`].
//! - Topics subscribed at the same frequency share a 242-byte budget, and at
//!   most 4 different frequencies can be in use (DJI's tutorial).
//! - Callbacks run on PSDK's internal thread and must not block: PSDK warns
//!   that this slows the whole SDK down up to losing the connection. Hand
//!   data to your own threads, e.g. through a channel.
//!
//! Data structs are `#[repr(C, packed)]`; copy fields out (`{ q.q0 }` or a
//! `let` binding) instead of taking references to them.

mod topics;

use core::cell::RefCell;
use std::collections::VecDeque;
use std::sync::Arc;

use dji_psdk::ffi::{Code, guard};
use dji_psdk::module::FcSubscription;
use dji_psdk::{check, sys};
use sys::zerocopy::{FromBytes, FromZeros, KnownLayout};

/// The topic types.
pub mod topic {
    pub use super::topics::*;
}

/// Result type of this crate.
pub type Result<T, E = Error> = core::result::Result<T, E>;

/// Errors of the telemetry module.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// An error from PSDK or the core crate.
    #[error(transparent)]
    Psdk(#[from] dji_psdk::Error),
    /// The named topic is already subscribed: the one requested, or another
    /// with the same PSDK topic ID. PSDK unsubscribes by ID, so one
    /// subscription per ID keeps that unambiguous.
    #[error("topic {0} is already subscribed")]
    AlreadySubscribed(&'static str),
    /// The named topic is not subscribed.
    #[error("topic {0} is not subscribed")]
    NotSubscribed(&'static str),
}

/// A telemetry topic. Implemented by the types in [`topic`] only.
pub trait Topic: topics::sealed::Sealed + 'static {
    /// The topic's data, a plain-data struct from [`sys`].
    type Data: FromBytes + KnownLayout + Copy + Send + 'static;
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
/// Opening takes the module's [token](dji_psdk::module), so there is at most
/// one handle at a time:
///
/// ```compile_fail,E0382
/// # fn run(psdk: dji_psdk::Psdk) -> dji_psdk_telemetry::Result<()> {
/// # use dji_psdk_telemetry::Telemetry;
/// let a = Telemetry::open(psdk.fc_subscription)?;
/// let b = Telemetry::open(psdk.fc_subscription)?; // the token was moved
/// # Ok(()) }
/// ```
///
/// [`close`](Self::close) gives the token back, to open the module again
/// later. Dropping the handle closes the module too, without giving the
/// token back. Either way, all subscriptions end
/// (`DjiFcSubscription_DeInit`).
///
/// The handle is `Send` but not `Sync`: PSDK does not document whether one
/// module may be used from several threads at once, so wrap it in a `Mutex`
/// to share it.
#[derive(Debug)]
pub struct Telemetry {
    /// `None` only during `close` and `drop`.
    token: Option<FcSubscription>,
    /// The subscribed topics, oldest first, as PSDK queues them.
    subscriptions: RefCell<VecDeque<Subscribed>>,
}

/// A topic in the subscription queue.
#[derive(Debug)]
struct Subscribed {
    id: sys::E_DjiFcSubscriptionTopic,
    name: &'static str,
}

impl Telemetry {
    /// Opens the telemetry module (`DjiFcSubscription_Init`).
    ///
    /// If this fails, the token is gone: PSDK's state of the module is
    /// unknown, so it is not used again in this process.
    #[doc(alias = "DjiFcSubscription_Init")]
    pub fn open(token: FcSubscription) -> Result<Self> {
        // SAFETY: the token proves that PSDK is started and that no other
        // handle to this module exists.
        check(unsafe { sys::DjiFcSubscription_Init() })?;
        Ok(Self {
            token: Some(token),
            subscriptions: RefCell::default(),
        })
    }

    /// Closes the module (`DjiFcSubscription_DeInit`), which ends all
    /// subscriptions, and gives the token back.
    ///
    /// If PSDK fails to close the module, the token is gone, as with
    /// [`open`](Self::open).
    #[doc(alias = "DjiFcSubscription_DeInit")]
    pub fn close(mut self) -> Result<FcSubscription> {
        let token = self
            .token
            .take()
            .expect("token present until close or drop");
        deinit()?;
        Ok(token)
    }

    /// Subscribes to `T` for polling with [`latest`](Self::latest). Blocks
    /// while PSDK confirms with the aircraft (up to about 1.2 s, per DJI).
    #[doc(alias = "DjiFcSubscription_SubscribeTopic")]
    pub fn subscribe<T: Topic>(&self, frequency: Frequency) -> Result<()> {
        self.subscribe_inner::<T>(frequency, None)
    }

    /// Subscribes to `T` and calls `callback` with every value. Blocks like
    /// [`subscribe`](Self::subscribe).
    ///
    /// The callback runs on PSDK's thread and must not block (see the
    /// [module docs](self)). It can still be running briefly after its
    /// subscription ends.
    #[doc(alias = "DjiFcSubscription_SubscribeTopic")]
    pub fn subscribe_with<T: Topic>(
        &self,
        frequency: Frequency,
        callback: impl Fn(&T::Data, Timestamp) + Send + Sync + 'static,
    ) -> Result<()> {
        // `read_from_bytes` copies, so PSDK's buffer may have any alignment.
        let raw: Arc<RawCallback> =
            Arc::new(
                move |bytes: &[u8], timestamp| match T::Data::read_from_bytes(bytes) {
                    Ok(data) => callback(&data, timestamp),
                    Err(e) => log::warn!("telemetry topic {}: {e}", T::NAME),
                },
            );
        self.subscribe_inner::<T>(frequency, Some(raw))
    }

    fn subscribe_inner<T: Topic>(
        &self,
        frequency: Frequency,
        callback: Option<Arc<RawCallback>>,
    ) -> Result<()> {
        // PSDK accepts a topic ID several times (at different frequencies),
        // but unsubscribes by ID only; one subscription per ID keeps that
        // unambiguous.
        if let Some(s) = self.subscriptions.borrow().iter().find(|s| s.id == T::ID) {
            return Err(Error::AlreadySubscribed(s.name));
        }
        let trampoline: sys::DjiReceiveDataOfTopicCallback = match &callback {
            Some(cb) => {
                // Installed first, so the first value is not missed.
                T::callback().set(cb.clone());
                Some(trampoline::<T>)
            }
            None => None,
        };
        // SAFETY: PSDK's telemetry module is open; the trampoline stays valid.
        let result = check(unsafe {
            sys::DjiFcSubscription_SubscribeTopic(T::ID, frequency.to_sys(), trampoline)
        });
        match result {
            Ok(()) => self.subscriptions.borrow_mut().push_back(Subscribed {
                id: T::ID,
                name: T::NAME,
            }),
            Err(_) => drop(T::callback().clear()),
        }
        Ok(result?)
    }

    /// Ends the oldest subscription and returns its topic's name, or `None`
    /// if nothing is subscribed. Blocks like [`subscribe`](Self::subscribe).
    ///
    /// PSDK keeps subscriptions in a queue and ends them in the order they
    /// were made, so this is the only one that can end on its own. To change
    /// a topic's frequency, end it and the ones before it, or close the
    /// module.
    #[doc(alias = "DjiFcSubscription_UnSubscribeTopic")]
    pub fn unsubscribe_oldest(&self) -> Result<Option<&'static str>> {
        let Some(id) = self.subscriptions.borrow().front().map(|s| s.id) else {
            return Ok(None);
        };
        // SAFETY: PSDK's telemetry module is open.
        check(unsafe { sys::DjiFcSubscription_UnSubscribeTopic(id) })?;
        let oldest = self.subscriptions.borrow_mut().pop_front();
        drop(topics::callbacks()[id as usize].clear());
        Ok(oldest.map(|s| s.name))
    }

    /// The latest value of `T`, which must be subscribed (with or without a
    /// callback).
    #[doc(alias = "DjiFcSubscription_GetLatestValueOfTopic")]
    pub fn latest<T: Topic>(&self) -> Result<(T::Data, Timestamp)> {
        // Checked here, as PSDK would answer for another topic with T's ID.
        if !self
            .subscriptions
            .borrow()
            .iter()
            .any(|s| s.name == T::NAME)
        {
            return Err(Error::NotSubscribed(T::NAME));
        }
        let size = u16::try_from(core::mem::size_of::<T::Data>()).expect("topic data fits u16");
        let mut data = T::Data::new_zeroed();
        let mut timestamp = Timestamp::default();
        // SAFETY: the buffer is `size` bytes; PSDK fails rather than write a
        // different size.
        check(unsafe {
            sys::DjiFcSubscription_GetLatestValueOfTopic(
                T::ID,
                (&raw mut data).cast(),
                size,
                &mut timestamp,
            )
        })?;
        // PSDK wrote nothing or a whole value; both are valid `FromBytes`.
        Ok((data, timestamp))
    }
}

impl Drop for Telemetry {
    fn drop(&mut self) {
        if self.token.take().is_some() {
            if let Err(e) = deinit() {
                log::warn!("closing the telemetry module failed: {e}");
            }
        }
    }
}

/// Closes the module and forgets all subscriptions. Called once per open
/// module, by `close` or `drop`.
fn deinit() -> Result<()> {
    // SAFETY: the module is open: the handle that calls this held the token.
    let result = check(unsafe { sys::DjiFcSubscription_DeInit() });
    // Also after a failure: PSDK's state is unknown then, and the module is
    // not used again (the token is gone).
    for callback in topics::callbacks() {
        drop(callback.clear());
    }
    Ok(result?)
}

unsafe extern "C" fn trampoline<T: Topic>(
    data: *const u8,
    size: u16,
    timestamp: *const Timestamp,
) -> Code {
    guard(T::NAME, || {
        if data.is_null() {
            return Ok(());
        }
        // SAFETY: PSDK passes `size` readable bytes and a valid timestamp
        // (or null).
        let bytes = unsafe { core::slice::from_raw_parts(data, size.into()) };
        let timestamp = unsafe { timestamp.as_ref() }.copied().unwrap_or_default();
        T::callback().call(|f| f(bytes, timestamp));
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    /// The trampoline, called the way PSDK calls it, passes the data and
    /// timestamp to the subscriber, and ignores null data and unsubscribed topics.
    #[test]
    fn trampoline_decodes_and_calls_the_callback() {
        type T = topic::Quaternion;
        static GOT: Mutex<Vec<(f32, u32)>> = Mutex::new(Vec::new());
        let raw: Arc<RawCallback> = Arc::new(|bytes, ts| {
            let q = sys::T_DjiFcSubscriptionQuaternion::read_from_bytes(bytes).unwrap();
            GOT.lock().unwrap().push(({ q.q1 }, ts.millisecond));
        });
        <T as topics::sealed::Sealed>::callback().set(raw);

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
        <T as topics::sealed::Sealed>::callback().clear();
        assert_eq!(unsafe { trampoline::<T>(bytes.as_ptr(), 16, &ts) }, 0);

        assert_eq!(*GOT.lock().unwrap(), vec![(1.5, 7)]);
    }

    /// The two topics DJI gives the same ID share their subscription state,
    /// so they exclude each other. Fails if a PSDK version gives them
    /// different IDs, and the docs on this need updating.
    #[cfg(psdk_3_13)]
    #[test]
    fn topics_with_the_same_id_share_their_callback() {
        use topics::sealed::Sealed;
        assert!(core::ptr::eq(
            topic::ImuAttiNaviDataWithTimestamp::callback(),
            topic::GimbalAnglesOnPosNo1::callback(),
        ));
    }
}
