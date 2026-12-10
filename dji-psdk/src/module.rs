//! Module tokens: the right to use one PSDK module.
//!
//! PSDK's modules, such as `DjiFcSubscription_*` and `DjiWidget_*`, exist
//! once per process. This crate hands out one token per module, and the
//! crate that wraps a module takes the token to open it. Tokens cannot be
//! created or copied outside this crate, so there is at most one handle per
//! module at a time.
//!
//! Tokens are named after PSDK's modules. The crates that wrap them choose
//! their own names: `dji_psdk_telemetry::Telemetry` opens [`FcSubscription`].
//!
//! # Where tokens come from
//!
//! - **Payload-side modules** provide functions of the payload to DJI Pilot
//!   and are set up before PSDK starts. Their tokens exist only inside
//!   [`PsdkSetup::start_with`](crate::PsdkSetup::start_with) and cannot
//!   leave it.
//! - **Consumer modules** use the aircraft's functions. Their tokens are
//!   fields of [`Psdk`](crate::Psdk), which exists once PSDK has started.
//!
//! Tokens for more modules are added as crates for them appear. Adding one
//! is not a breaking change.
//!
//! # Guarantees, for crates that wrap a module
//!
//! While you hold a token:
//!
//! - PSDK is initialized: `DjiCore_Init` succeeded.
//! - For a consumer module's token, PSDK is also started:
//!   `DjiCore_ApplicationStart` succeeded. For a payload-side module's
//!   token, it is not started yet.
//! - No other code holds the same token, so nothing else in the process
//!   uses that module through a safe API.
//!
//! The module crate's `unsafe` calls into PSDK can rely on these guarantees.
//! They do not cover raw [`sys`](crate::sys) calls made elsewhere, which is
//! why those are `unsafe`.
//!
//! # Opening and closing
//!
//! Module crates follow this convention:
//!
//! - The handle's constructor takes the token by value and keeps it.
//! - If PSDK can close the module (it has a `DeInit` function), a
//!   `close(self)` method closes it and returns the token, so the module can
//!   be opened again. Otherwise the module stays open until the process
//!   exits.
//! - Dropping the handle of a module that can be closed closes it, without
//!   returning the token.
//! - When opening or closing fails, the token is gone, as PSDK's state of
//!   the module is unknown. The same holds if the handle is leaked with
//!   [`mem::forget`](core::mem::forget).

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
    /// Subscribing to aircraft data (telemetry).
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
