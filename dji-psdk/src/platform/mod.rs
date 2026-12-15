//! The platform layer: the OS and hardware functions PSDK calls into.
//!
//! PSDK does not talk to the operating system or the hardware itself. The
//! application registers C functions for threads, timing, files and the
//! links to the aircraft. [`Platform`] collects and registers them.
//!
//! - **Built in:** the OSAL (threads, mutexes, semaphores, time, memory),
//!   the file system and IPv4 sockets, on pthreads, libc and `std`.
//! - **Implemented through traits:** the links to the aircraft, [`Uart`],
//!   [`UsbBulk`], [`Network`] and [`I2c`]. The [`linux`] module implements
//!   [`Uart`] and [`UsbBulk`] for standard Linux devices.
//!
//! ```
//! use dji_psdk::platform::{Platform, linux::LinuxUart};
//!
//! let platform = Platform::new(LinuxUart::new("/dev/ttyUSB0"));
//! ```
//!
//! The platform is passed to [`Psdk::builder`](crate::Psdk::builder), which
//! registers it with PSDK as the first step of
//! [`init`](crate::PsdkBuilder::init).
//!
//! # Calls from PSDK
//!
//! PSDK calls the trait methods on its own threads. They run with thread
//! cancellation disabled, because the built-in OSAL stops PSDK's threads by
//! cancelling them. A trait method that blocks therefore also delays
//! stopping the thread that called it, until the method returns. A thread
//! that PSDK stops between calls stops before its next call.
//!
//! PSDK may use an object after closing it, such as reading from a port it
//! has closed. A call that is running when PSDK closes the object keeps
//! using it, and the object is dropped when that call returns. A later call
//! with the closed handle fails, or reaches an object that PSDK has opened
//! since, like a reused file descriptor in C.
//!
//! A panic in a trait method is logged with the [`log`] crate and reported
//! to PSDK as an error code. PSDK keeps running.

// PSDK stops its tasks with `TaskDestroy`, which the OSAL implements with
// `pthread_cancel` like DJI's Linux sample, and cancellation unwinding
// through Rust frames is undefined behavior. So:
//
// - The OSAL and sockets are in C (`csrc/platform.c`, see `os`): a task
//   blocked in a sleep, semaphore wait or socket call has only C frames on
//   its stack.
// - All Rust code PSDK calls runs in `ffi::guard`, which disables
//   cancellation until it returns.
// - PSDK calls the Rust handlers through C fronts (`fronts!`) that act on a
//   pending cancel first. Without them, a task that only calls Rust
//   handlers, like PSDK's link task polling the UART, never stops. pgrx and
//   mlua handle Postgres' and Lua's longjmp the same way: Rust code runs
//   guarded, and the jump happens only at the boundary, after the Rust
//   frames have returned. Here that boundary is a C frame, as the C-unwind
//   RFC (2945) leaves forced unwinding even through Rust frames without
//   destructors unspecified. A front can also run below Rust frames, when a
//   Rust callback on a PSDK task calls into PSDK and PSDK calls a handler.
//   The callback's `guard` has disabled cancellation there, so
//   `pthread_testcancel` does nothing, and the cancel takes effect at the
//   task's next cancellation point.
//
// PSDK documents nothing about handle lifetimes, and its link task reads a
// UART handle while PSDK closes and reopens the port. So handles are keys
// into objects that Rust owns (`handles::Handles`), not pointers.

/// Declares C fronts from `csrc/platform.c`: for each, the front that PSDK
/// calls and the setter for the Rust function behind it.
///
/// The bindgen types make assigning a front to a handler table field, and
/// passing a function to its setter, check the signatures.
macro_rules! fronts {
    ($($(#[$attr:meta])* $front:ident, $set:ident: fn($($ty:ty),* $(,)?);)*) => {
        unsafe extern "C" {
            $(
                $(#[$attr])*
                fn $front($(_: $ty),*) -> crate::ffi::Code;
                $(#[$attr])*
                safe fn $set(rust: unsafe extern "C" fn($($ty),*) -> crate::ffi::Code);
            )*
        }
    };
}

/// Sets the Rust function behind a C front and returns the front, for a
/// handler table.
// Taking the setter, the Rust function and the front together means a front
// is never registered before its Rust function is set. A front whose function
// is unset would call a null pointer.
fn front<F>(set: extern "C" fn(F), rust: F, front: F) -> Option<F> {
    set(rust);
    Some(front)
}

mod fs;
mod hal;
mod handles;
pub mod linux;
mod os;

pub use hal::{
    Channel, I2c, I2cConfig, Network, USB_BULK_CHANNELS, Uart, UartNum, UsbBulk,
    UsbBulkChannelInfo, UsbBulkDeviceInfo, UsbId,
};

use crate::Result;

type Installer = Box<dyn FnOnce() -> Result<()> + Send>;

/// The OS and hardware functions to register with PSDK.
///
/// The OSAL and the file system are always registered, and the UART link is
/// required. Which other links a payload needs depends on the aircraft and
/// the connection, see DJI's
/// [PSDK tutorial](https://developer.dji.com/doc/payload-sdk-tutorial/en/).
#[must_use = "a Platform does nothing until it is passed to Psdk::builder"]
pub struct Platform {
    uart: Installer,
    usb_bulk: Option<Installer>,
    network: Option<Installer>,
    #[cfg_attr(not(psdk_3_13), allow(dead_code))]
    i2c: Option<Installer>,
}

impl Platform {
    /// Creates a platform with `uart` as the serial link to the aircraft.
    pub fn new<U: Uart>(uart: U) -> Self {
        Self {
            uart: Box::new(move || hal::install_uart(uart)),
            usb_bulk: None,
            network: None,
            i2c: None,
        }
    }

    /// Adds a USB bulk link.
    pub fn usb_bulk<B: UsbBulk>(mut self, usb_bulk: B) -> Self {
        self.usb_bulk = Some(Box::new(move || hal::install_usb_bulk(usb_bulk)));
        self
    }

    /// Adds a network link, and registers the built-in sockets with it.
    pub fn network<N: Network>(mut self, network: N) -> Self {
        self.network = Some(Box::new(move || {
            hal::install_network(network)?;
            os::install_sockets()
        }));
        self
    }

    /// Adds an I2C bus. Requires PSDK 3.13.1 or newer.
    #[cfg(psdk_3_13)]
    pub fn i2c<I: I2c>(mut self, i2c: I) -> Self {
        self.i2c = Some(Box::new(move || hal::install_i2c(i2c)));
        self
    }

    /// Registers everything with PSDK. PSDK keeps the functions for the
    /// lifetime of the process, so this must run at most once per process;
    /// the session's init flag ensures that.
    pub(crate) fn install(self) -> Result<()> {
        // The OSAL comes first: the other modules may use it while registering.
        os::install_osal()?;
        fs::install()?;
        (self.uart)()?;
        if let Some(install) = self.usb_bulk {
            install()?;
        }
        if let Some(install) = self.network {
            install()?;
        }
        if let Some(install) = self.i2c {
            install()?;
        }
        Ok(())
    }
}

impl core::fmt::Debug for Platform {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Platform")
            .field("usb_bulk", &self.usb_bulk.is_some())
            .field("network", &self.network.is_some())
            .field("i2c", &self.i2c.is_some())
            .finish_non_exhaustive()
    }
}

// ---- Calling Rust from PSDK ------------------------------------------------

/// Returns the PSDK code for an I/O error from a trait method, and logs the
/// error.
pub(crate) fn io_code(what: &str, err: &std::io::Error) -> crate::ffi::Code {
    use crate::ffi::code;
    use std::io::ErrorKind::*;
    log::warn!("{what} failed: {err}");
    match err.kind() {
        InvalidInput => code::INVALID_PARAMETER,
        NotFound => code::NOT_FOUND,
        TimedOut => code::TIMEOUT,
        Unsupported => code::NONSUPPORT,
        OutOfMemory => code::MEMORY_ALLOC_FAILED,
        _ => code::SYSTEM_ERROR,
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::*;
    use crate::sys;

    struct NoUart;

    impl Uart for NoUart {
        type Port = std::fs::File;
        fn open(&self, _: UartNum, _: u32) -> io::Result<std::fs::File> {
            Err(io::ErrorKind::Unsupported.into())
        }
    }

    /// PSDK accepts our handler tables and hands out our OSAL, which works when
    /// called the way PSDK calls it. This is the only test in this binary that
    /// registers with libpayloadsdk, as registration is process-wide.
    #[test]
    fn install_registers_handlers_with_psdk() {
        // SAFETY: the getter only reads PSDK's registered handlers.
        assert!(unsafe { sys::DjiPlatform_GetOsalHandler() }.is_null());
        // SAFETY: as above.
        assert!(unsafe { sys::DjiPlatform_GetFileSystemHandler() }.is_null());

        Platform::new(NoUart).install().unwrap();

        // PSDK now hands out our OSAL. Use it the way PSDK would.
        // SAFETY: the OSAL is registered, so the pointer is valid.
        let osal = unsafe { &*sys::DjiPlatform_GetOsalHandler() };
        let (mut t0, mut t1) = (0u64, 0u64);
        // SAFETY: our OSAL functions, with valid out pointers.
        unsafe {
            assert_eq!(osal.GetTimeUs.unwrap()(&mut t0), 0);
            assert_eq!(osal.TaskSleepMs.unwrap()(5), 0);
            assert_eq!(osal.GetTimeUs.unwrap()(&mut t1), 0);
        }
        assert!(t1 - t0 >= 5_000);
        // SAFETY: as above.
        assert!(!unsafe { sys::DjiPlatform_GetFileSystemHandler() }.is_null());
        // No network was added, so no sockets either.
        // SAFETY: as above.
        assert!(unsafe { sys::DjiPlatform_GetSocketHandler() }.is_null());
    }
}
