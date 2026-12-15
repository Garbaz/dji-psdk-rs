//! Aircraft telemetry for [`dji_psdk`]: PSDK's data subscription module,
//! `DjiFcSubscription_*`.
//!
//! Each topic is a type in [`topic`]. Its data is a struct from [`sys`].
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
//! # Subscriptions
//!
//! - Subscriptions form a queue: only the oldest one can end on its own,
//!   with [`Telemetry::unsubscribe_oldest`]. Closing the module ends all of
//!   them.
//! - Only one topic per PSDK topic ID can be subscribed at a time. From PSDK
//!   3.13 on, `topic::ImuAttiNaviDataWithTimestamp` and
//!   `topic::GimbalAnglesOnPosNo1` share an ID.
//! - PSDK limits the topics and frequencies that can be subscribed together,
//!   see [`sys::DjiFcSubscription_SubscribeTopic`].
//! - Callbacks run on PSDK's thread and must not block it. Hand data to your
//!   own threads, for example through a channel.
//!
//! The data structs are `#[repr(C, packed)]`. Copy fields out, with
//! `{ q.q0 }` or a `let` binding, instead of taking references to them.
//!
//! # Serde
//!
//! The `serde` feature implements [serde](https://serde.rs)'s `Serialize`
//! and `Deserialize` for [`Frequency`]. The data structs from [`sys`] do not
//! implement them.

mod topics;

use core::cell::RefCell;
use std::collections::VecDeque;
use std::sync::Arc;

use dji_psdk::ffi::{Code, guard};
use dji_psdk::module::FcSubscription;
use dji_psdk::{check, sys};
use sys::zerocopy::{FromBytes, FromZeros, KnownLayout};

/// The telemetry topics, one type per PSDK topic.
pub mod topic {
    pub use super::topics::*;
}

/// A specialized [`Result`](core::result::Result) type for telemetry
/// operations.
pub type Result<T, E = Error> = core::result::Result<T, E>;

/// An error from the telemetry module.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// An error from PSDK or the core crate.
    #[error(transparent)]
    Psdk(#[from] dji_psdk::Error),
    /// A topic with the requested topic's PSDK topic ID is subscribed: the
    /// requested topic, or one that shares its ID. The error holds its name.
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

/// The time of a value, as PSDK reports it.
pub type Timestamp = sys::T_DjiDataTimestamp;

/// How often PSDK delivers a topic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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

/// A callback as stored per topic ID. It takes the raw bytes and decodes
/// them itself.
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
/// The handle is `Send` but not `Sync`, as PSDK does not document whether a
/// module may be used from several threads at once. Wrap it in a
/// [`Mutex`](std::sync::Mutex) to share it.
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
    /// Opens the telemetry module.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Psdk`] if PSDK fails to open the module. The token
    /// is gone then, as PSDK's state of the module is unknown.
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

    /// Closes the module, which ends all subscriptions, and returns the
    /// token.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Psdk`] if PSDK fails to close the module. The token
    /// is gone then, as with [`open`](Self::open).
    #[doc(alias = "DjiFcSubscription_DeInit")]
    pub fn close(mut self) -> Result<FcSubscription> {
        let token = self
            .token
            .take()
            .expect("token present until close or drop");
        deinit()?;
        Ok(token)
    }

    /// Subscribes to `T`, for polling with [`latest`](Self::latest).
    ///
    /// Blocks until PSDK has set up the subscription. See
    /// [`sys::DjiFcSubscription_SubscribeTopic`] for PSDK's limits.
    ///
    /// # Errors
    ///
    /// - [`Error::AlreadySubscribed`] if `T`, or a topic that shares its PSDK
    ///   topic ID, is subscribed.
    /// - [`Error::Psdk`] if PSDK rejects the subscription.
    #[doc(alias = "DjiFcSubscription_SubscribeTopic")]
    pub fn subscribe<T: Topic>(&self, frequency: Frequency) -> Result<()> {
        self.subscribe_inner::<T>(frequency, None)
    }

    /// Subscribes to `T` and calls `callback` with every value.
    ///
    /// The callback runs on PSDK's thread and must not block it. It can
    /// still be running briefly after its subscription ends. A value whose
    /// size does not match `T::Data` is logged and skipped. Otherwise this
    /// is like [`subscribe`](Self::subscribe).
    ///
    /// # Errors
    ///
    /// As for [`subscribe`](Self::subscribe).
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
    /// if nothing is subscribed.
    ///
    /// PSDK ends subscriptions in the order they were made, so the oldest is
    /// the only one that can end on its own. To change a topic's frequency,
    /// end it and the subscriptions before it, or close the module.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Psdk`] if PSDK fails to end the subscription. It
    /// stays the oldest then.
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

    /// Returns the latest value of `T` and its timestamp.
    ///
    /// # Errors
    ///
    /// - [`Error::NotSubscribed`] if `T` is not subscribed, with or without
    ///   a callback.
    /// - [`Error::Psdk`] if PSDK fails to return the value.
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

/// Passes a value of `T` from PSDK to `T`'s callback.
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
        // SAFETY: as above.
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
        // SAFETY: `bytes` has 16 bytes and `ts` is valid, as PSDK passes them.
        let code = unsafe { trampoline::<T>(bytes.as_ptr(), 16, &ts) };
        assert_eq!(code, 0);
        // No callback for null data or without a subscriber.
        // SAFETY: the trampoline accepts null data.
        assert_eq!(unsafe { trampoline::<T>(core::ptr::null(), 0, &ts) }, 0);
        <T as topics::sealed::Sealed>::callback().clear();
        // SAFETY: as for the first call.
        assert_eq!(unsafe { trampoline::<T>(bytes.as_ptr(), 16, &ts) }, 0);

        assert_eq!(*GOT.lock().unwrap(), vec![(1.5, 7)]);
    }

    /// The two topics that DJI gives the same ID share their callback slot.
    /// Fails if a PSDK version gives them different IDs, so that the docs
    /// that name them can be updated.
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

/// Compiles the README's example as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
