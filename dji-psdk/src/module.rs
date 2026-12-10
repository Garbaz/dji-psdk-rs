//! Module tokens: the right to use one PSDK module.
//!
//! PSDK's modules (`DjiFcSubscription_*`, `DjiWidget_*`, ...) are global:
//! each exists once per process. This crate hands out one token per module,
//! and the crates that wrap a module (such as `dji-psdk-telemetry`) take the
//! token to open it. Tokens cannot be created or copied outside this crate,
//! so two handles to the same module cannot exist at the same time.
//!
//! Tokens are named after PSDK's modules; the crates that wrap them choose
//! their own names (`FcSubscription` is opened by `dji_psdk_telemetry::Telemetry`).
//!
//! # Where tokens come from
//!
//! - **Payload-side modules** (those that provide functions of the payload
//!   to DJI Pilot) must be set up before PSDK starts. Their tokens exist only
//!   inside [`PsdkSetup::start_with`](crate::PsdkSetup::start_with) and cannot
//!   leave it.
//! - **Consumer modules** (those that use the aircraft's functions) are
//!   fields of [`Psdk`](crate::Psdk), which exists once PSDK has started.
//!
//! Tokens for more modules are added as crates for them appear; adding one
//! is not a breaking change.
//!
//! # Guarantees, for crates that wrap a module
//!
//! While you hold a token:
//!
//! - PSDK is initialized (`DjiCore_Init` succeeded). For a consumer
//!   module's token, PSDK is also started (`DjiCore_ApplicationStart`
//!   succeeded); for a payload-side module's token, it is not started yet.
//! - No other code holds the same token, so nothing else in the process
//!   uses that module through a safe API.
//!
//! These guarantees are what the `SAFETY` comments of the module's FFI
//! calls rely on. They do not cover raw [`sys`](crate::sys) calls, which are
//! `unsafe` for exactly this reason.
//!
//! # Opening and closing
//!
//! The convention for module crates: the handle's constructor takes the
//! token by value and keeps it. If the module can be closed (PSDK has a
//! `DeInit` for it), a `close(self)` method closes it and gives the token
//! back, so the module can be opened again. Otherwise the module stays open
//! until the process exits.
//!
//! When opening or closing fails, the token is gone: PSDK's state for the
//! module is unknown then, and it is not used again in this process. The
//! same holds if the handle is leaked with [`mem::forget`](core::mem::forget).
//! Dropping the handle of a module that can be closed closes it without
//! giving the token back.

use core::marker::PhantomData;

macro_rules! consumer_tokens {
    ($( $(#[$doc:meta])* $name:ident => $prefix:literal; )*) => {
        $(
            #[doc = concat!("Token for PSDK's consumer module `", $prefix, "_*`.")]
            ///
            $(#[$doc])*
            #[derive(Debug)]
            pub struct $name {
                _private: (),
            }

            impl $name {
                pub(crate) const fn new() -> Self {
                    Self { _private: () }
                }
            }
        )*
    };
}

macro_rules! payload_tokens {
    ($( $(#[$doc:meta])* $name:ident => $prefix:literal; )*) => {
        $(
            #[doc = concat!("Token for PSDK's payload-side module `", $prefix, "_*`.")]
            ///
            /// Only available inside [`PsdkSetup::start_with`](crate::PsdkSetup::start_with).
            $(#[$doc])*
            #[derive(Debug)]
            pub struct $name<'setup> {
                _setup: Setup<'setup>,
            }

            impl<'setup> $name<'setup> {
                pub(crate) const fn new() -> Self {
                    Self { _setup: PhantomData }
                }
            }
        )*
    };
}

/// Ties payload-side tokens to one `start_with` call. Invariant in
/// `'setup`, like `std::thread::Scope`, so that a token cannot be coerced
/// to a lifetime that outlives the closure.
type Setup<'setup> = PhantomData<fn(&'setup ()) -> &'setup ()>;

consumer_tokens! {
    /// Telemetry: subscribing to aircraft data.
    FcSubscription => "DjiFcSubscription";
    /// Flight control.
    FlightController => "DjiFlightController";
    /// Controlling the aircraft's cameras.
    CameraManager => "DjiCameraManager";
    /// Controlling the aircraft's gimbals.
    GimbalManager => "DjiGimbalManager";
}

payload_tokens! {
    /// Making the payload appear as a camera in DJI Pilot.
    PayloadCamera => "DjiPayloadCamera";
    /// Widgets (buttons, switches, ...) for the payload in DJI Pilot.
    Widget => "DjiWidget";
}
