//! The platform layer: the OS and hardware functions PSDK calls into.
//!
//! PSDK does not talk to the operating system or the hardware itself. Before
//! it starts, the application registers tables of C functions for threads,
//! timing, files and the links to the aircraft (UART, USB bulk, network,
//! I2C). [`Platform`] builds and registers these tables.
//!
//! - **Built in, not replaceable:** the OSAL (threads, mutexes, semaphores,
//!   time, memory), the file system and IPv4 sockets, on pthreads, libc and
//!   `std`.
//! - **Your choice, via traits:** the hardware links ([`Uart`], [`UsbBulk`],
//!   [`Network`], [`I2c`]). [`linux`] has default implementations of [`Uart`]
//!   and [`UsbBulk`] for standard Linux devices; implement the traits
//!   yourself for anything else.
//!
//! ```no_run
//! use dji_psdk::platform::{Platform, linux::LinuxUart};
//!
//! Platform::new(LinuxUart::new("/dev/ttyUSB0")).install()?;
//! # Ok::<(), dji_psdk::Error>(())
//! ```
//!
//! # Threads and cancellation
//!
//! PSDK runs its own tasks (threads created through the OSAL) and stops them
//! with `TaskDestroy`, which DJI's Linux sample implements with
//! `pthread_cancel`. Cancelling a thread unwinds its stack, and unwinding
//! through Rust frames that way is undefined behaviour. This crate therefore:
//!
//! - implements the OSAL and sockets in C (`csrc/platform.c`), registered
//!   with PSDK directly, so a task blocked in a sleep, semaphore wait or
//!   socket call has only C frames on its stack when it is cancelled;
//! - runs all Rust code called from PSDK (the trait methods below, file
//!   system calls, and later callbacks) with cancellation disabled. A pending
//!   cancel then takes effect at the task's next cancellation point in C.
//!
//! As a consequence, a trait method that blocks also delays the stopping of
//! the PSDK task that called it until it returns. Keep blocking calls bounded
//! where you can.
//!
//! Panics in trait methods are caught and reported to PSDK as an error code
//! (and logged with the [`log`] crate). PSDK continues running.

mod fs;
mod hal;
pub mod linux;
mod os;

use core::sync::atomic::{AtomicBool, Ordering};

pub use hal::{
    Channel, I2c, I2cBus, I2cConfig, Network, USB_BULK_CHANNELS, Uart, UartNum, UsbBulk,
    UsbBulkChannelInfo, UsbBulkDeviceInfo, UsbId,
};

use crate::{Result, error};

type Installer = Box<dyn FnOnce() -> Result<()> + Send>;

/// The OS and hardware functions PSDK uses, ready to be registered.
///
/// The OSAL and file system are always registered. Of the hardware links,
/// UART is required; USB bulk, network and I2C depend on your aircraft and
/// connection (see DJI's [PSDK tutorial](https://developer.dji.com/doc/payload-sdk-tutorial/en/)).
#[must_use = "a Platform does nothing until it is installed"]
pub struct Platform {
    uart: Installer,
    usb_bulk: Option<Installer>,
    network: Option<Installer>,
    #[cfg_attr(not(psdk_3_13), allow(dead_code))]
    i2c: Option<Installer>,
}

impl Platform {
    /// A platform using `uart` for the serial link to the aircraft.
    pub fn new<U: Uart>(uart: U) -> Self {
        Self {
            uart: Box::new(move || hal::install_uart(uart)),
            usb_bulk: None,
            network: None,
            i2c: None,
        }
    }

    /// Adds a USB bulk link (used e.g. for video streams and media files).
    pub fn usb_bulk<B: UsbBulk>(mut self, usb_bulk: B) -> Self {
        self.usb_bulk = Some(Box::new(move || hal::install_usb_bulk(usb_bulk)));
        self
    }

    /// Adds a network link. This also registers the built-in sockets, which
    /// PSDK needs for e.g. camera streams over the network.
    pub fn network<N: Network>(mut self, network: N) -> Self {
        self.network = Some(Box::new(move || {
            hal::install_network(network)?;
            os::install_sockets()
        }));
        self
    }

    /// Adds an I2C bus. Only available from PSDK 3.13.1 on.
    #[cfg(psdk_3_13)]
    pub fn i2c<I: I2c>(mut self, i2c: I) -> Self {
        self.i2c = Some(Box::new(move || hal::install_i2c(i2c)));
        self
    }

    /// Registers everything with PSDK.
    ///
    /// PSDK keeps the registered functions for the lifetime of the process,
    /// so this works once per process. Later calls return an error with code
    /// `DJI_ERROR_SYSTEM_MODULE_CODE_BUSY`, also when the first call failed.
    pub fn install(self) -> Result<()> {
        static INSTALLED: AtomicBool = AtomicBool::new(false);
        if INSTALLED.swap(true, Ordering::SeqCst) {
            return Err(error::from_code(
                crate::sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_BUSY,
            ));
        }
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

/// A PSDK return code.
pub(crate) type Code = crate::sys::T_DjiReturnCode;

// `DjiErrorCode` is `c_ulong` on 64-bit targets but `c_ulonglong` on armv7.
#[allow(clippy::unnecessary_cast)]
pub(crate) mod code {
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

/// Disables cancellation of the current thread until dropped (see the
/// module docs). Not a cancellation point itself, neither is the restore.
struct NoCancel(core::ffi::c_int);

impl NoCancel {
    fn new() -> Self {
        // SAFETY: only changes the calling thread's cancel state.
        Self(unsafe { os::dji_psdk_rs_cancel_disable() })
    }
}

impl Drop for NoCancel {
    fn drop(&mut self) {
        // SAFETY: restores the state saved in `new` on the same thread.
        unsafe { os::dji_psdk_rs_cancel_restore(self.0) }
    }
}

/// Runs Rust code called from PSDK: with cancellation disabled, and with
/// panics turned into `SYSTEM_ERROR` instead of unwinding into C.
/// `what` names the operation in log messages.
pub(crate) fn ffi_guard(what: &str, f: impl FnOnce() -> Result<(), Code>) -> Code {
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

/// Maps an I/O error from a trait method to a PSDK code, logging it.
pub(crate) fn io_code(what: &str, err: &std::io::Error) -> Code {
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
    use super::*;

    #[test]
    fn guard_turns_panics_into_system_error() {
        let code = ffi_guard("test", || panic!("boom"));
        assert_eq!(code, code::SYSTEM_ERROR);
    }

    #[test]
    fn guard_passes_codes_through() {
        assert_eq!(ffi_guard("test", || Ok(())), code::SUCCESS);
        assert_eq!(ffi_guard("test", || Err(code::TIMEOUT)), code::TIMEOUT);
    }
}
