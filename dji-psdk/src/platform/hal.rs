//! Hardware-link traits and the C trampolines that call them.

use core::any::Any;
use core::ffi::{CStr, c_char, c_void};
use std::io;
use std::net::Ipv4Addr;
use std::sync::OnceLock;
#[cfg(psdk_3_13)]
use std::sync::{Mutex, PoisonError};

use super::handles::Handles;
use super::{front, io_code};
use crate::ffi::{Code, code, guard};
use crate::sys;
use crate::{Result, check};

/// A USB vendor and product ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UsbId {
    pub vid: u16,
    pub pid: u16,
}

/// An open, bidirectional byte link: a serial port or a USB bulk channel.
///
/// PSDK may read and write from different threads at the same time, so a
/// channel is read and written through shared references, as
/// [`File`](std::fs::File) and [`TcpStream`](std::net::TcpStream) are. This
/// trait is implemented for every type `T` for which `&T` implements
/// [`io::Read`] and [`io::Write`].
///
/// PSDK only learns how many bytes were transferred. For a read, `Ok(0)`,
/// [`WouldBlock`](io::ErrorKind::WouldBlock),
/// [`TimedOut`](io::ErrorKind::TimedOut) and
/// [`Interrupted`](io::ErrorKind::Interrupted) all reach it as 0 bytes. A
/// write that is [`Interrupted`](io::ErrorKind::Interrupted) is retried. A
/// write that returns `Ok(0)`, or fails with any other error, reaches PSDK
/// as an error and is logged.
///
/// PSDK polls the UART, so a UART read should return promptly when there is
/// no data. USB bulk reads may block until data arrives.
///
/// # Examples
///
/// ```
/// use std::io::{self, Read, Write};
///
/// /// A channel that discards what is written and never has data.
/// struct Null;
///
/// impl Read for &Null {
///     fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
///         Err(io::ErrorKind::WouldBlock.into())
///     }
/// }
///
/// impl Write for &Null {
///     fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
///         Ok(buf.len())
///     }
///     fn flush(&mut self) -> io::Result<()> {
///         Ok(())
///     }
/// }
///
/// fn assert_channel<T: dji_psdk::platform::Channel>() {}
/// assert_channel::<Null>();
/// assert_channel::<std::fs::File>();
/// ```
pub trait Channel: shared::Shared + Send + Sync + 'static {}

impl<T> Channel for T
where
    T: Send + Sync + 'static,
    for<'a> &'a T: io::Read + io::Write,
{
}

// Seals `Channel` and gives the trampolines its methods: bounds on `&Self`
// are not implied by `T: Channel`, but supertrait methods are available.
mod shared {
    use std::io;

    pub trait Shared {
        fn read(&self, buf: &mut [u8]) -> io::Result<usize>;
        fn write(&self, buf: &[u8]) -> io::Result<usize>;
    }

    impl<T> Shared for T
    where
        for<'a> &'a T: io::Read + io::Write,
    {
        fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
            io::Read::read(&mut &*self, buf)
        }

        fn write(&self, buf: &[u8]) -> io::Result<usize> {
            io::Write::write(&mut &*self, buf)
        }
    }
}

// ---- UART ------------------------------------------------------------------

/// The serial ports PSDK uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UartNum {
    /// The main serial link to the aircraft.
    Uart0,
    /// A second serial link that some aircraft ports use, see
    /// [`sys::E_DjiHalUartNum_DJI_HAL_UART_NUM_1`].
    Uart1,
}

/// The serial links to the aircraft. Every [`Platform`](super::Platform)
/// has one.
pub trait Uart: Send + Sync + 'static {
    type Port: Channel;

    /// Opens `num` with 8N1 framing at `baud_rate`, without flow control.
    fn open(&self, num: UartNum, baud_rate: u32) -> io::Result<Self::Port>;

    /// Returns `true` if `num` is connected.
    ///
    /// The default returns `true`, as a serial port has no general way to
    /// tell.
    fn is_connected(&self, num: UartNum) -> bool {
        let _ = num;
        true
    }

    /// Returns the USB ID of the USB serial adapter that is connected to the
    /// aircraft, for PSDK's `UartGetDeviceInfo`.
    ///
    /// PSDK asks for it from version 3.13.1 on. For the default, `None`,
    /// the function is not registered.
    fn usb_device_info(&self) -> Option<UsbId> {
        None
    }
}

// ---- USB bulk --------------------------------------------------------------

/// One USB bulk channel: its interface number and endpoint addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UsbBulkChannelInfo {
    pub interface: u16,
    pub endpoint_in: u16,
    pub endpoint_out: u16,
}

/// The USB ID and bulk channels this computer reports in device mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UsbBulkDeviceInfo {
    pub id: UsbId,
    /// The channels, in PSDK's order. PSDK before 3.13.1 uses the first two
    /// only.
    pub channels: [UsbBulkChannelInfo; 3],
}

/// The USB bulk link to the aircraft.
pub trait UsbBulk: Send + Sync + 'static {
    type Channel: Channel;

    /// Opens a bulk channel.
    ///
    /// `host` is the USB device to open in host mode, or `None` in device
    /// (gadget) mode.
    fn open(&self, channel: UsbBulkChannelInfo, host: Option<UsbId>) -> io::Result<Self::Channel>;

    /// Returns this computer's USB ID and channels for device mode.
    fn device_info(&self) -> UsbBulkDeviceInfo;
}

/// The number of USB bulk channels of the PSDK version in use.
pub const USB_BULK_CHANNELS: usize = sys::E_DjiHalUsbBulkNum_DJI_HAL_USB_BULK_NUM_MAX as usize;

// ---- Network ---------------------------------------------------------------

/// The network link to the aircraft.
pub trait Network: Send + Sync + 'static {
    /// A value that is kept while the link is up and dropped when PSDK
    /// takes it down.
    type Link: Send + Sync + 'static;

    /// Brings the link up, with the address PSDK assigns to the local
    /// interface.
    ///
    /// An implementation can configure the interface here, which usually
    /// needs root. If the system configures it already, this only returns
    /// the link value.
    fn init(&self, ip: Ipv4Addr, netmask: Ipv4Addr) -> io::Result<Self::Link>;

    /// Returns the USB ID of the USB network adapter connected to the
    /// aircraft.
    fn adapter(&self) -> UsbId;
}

// ---- I2C -------------------------------------------------------------------

/// The parameters PSDK opens an I2C bus with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct I2cConfig {
    /// `i2cSpeed` as PSDK passes it.
    pub speed: u32,
    /// `devAddress` as PSDK passes it.
    pub address: u16,
}

/// The I2C bus PSDK uses as master, from version 3.13.1 on.
pub trait I2c: Send + Sync + 'static {
    /// An open bus, such as `linux_embedded_hal::I2cdev`.
    ///
    /// Addresses are 7-bit, and PSDK's calls with an address above `0x7f`
    /// fail. PSDK does not specify the width of its `u16` addresses, and
    /// DJI's sample implementations all use 7-bit addressing.
    type Bus: embedded_hal::i2c::I2c + Send + 'static;

    /// Opens the bus with PSDK's `config`.
    fn open(&self, config: I2cConfig) -> io::Result<Self::Bus>;
}

// ---- Trampolines -----------------------------------------------------------
//
// PSDK's callbacks carry no user data, so each implementation is stored in a
// static, together with the objects it opened, and the trampolines are
// generic over its type. PSDK calls them through C fronts (`fronts!`), and
// refers to open objects by handles (`Handles`).

/// An installed implementation and the objects it opened.
struct Installed<T, O> {
    imp: T,
    handles: Handles<O>,
}

type Slot = OnceLock<Box<dyn Any + Send + Sync>>;

static UART: Slot = OnceLock::new();
static USB_BULK: Slot = OnceLock::new();
static NETWORK: Slot = OnceLock::new();
#[cfg(psdk_3_13)]
static I2C: Slot = OnceLock::new();

fn store<T, O>(slot: &Slot, imp: T)
where
    T: Send + Sync + 'static,
    O: Send + Sync + 'static,
{
    let installed = Installed::<T, O> {
        imp,
        handles: Handles::new(),
    };
    if slot.set(Box::new(installed)).is_err() {
        unreachable!("Platform::install runs once");
    }
}

fn load<T: 'static, O: 'static>(slot: &'static Slot) -> &'static Installed<T, O> {
    slot.get()
        .and_then(|b| b.downcast_ref())
        .expect("platform implementation not installed")
}

/// Returns the out parameter `p` as a reference.
///
/// # Safety
///
/// `p` must be null or valid for writes during `'a`.
unsafe fn out<'a, T>(p: *mut T) -> Result<&'a mut T, Code> {
    // SAFETY: by the caller.
    unsafe { p.as_mut() }.ok_or(code::INVALID_PARAMETER)
}

/// Returns the input buffer `buf` as a slice.
///
/// # Safety
///
/// `buf` must be null or valid for reads of `len` bytes during `'a`.
unsafe fn in_buf<'a>(buf: *const u8, len: u32) -> Result<&'a [u8], Code> {
    if buf.is_null() {
        return Err(code::INVALID_PARAMETER);
    }
    // SAFETY: by the caller.
    Ok(unsafe { core::slice::from_raw_parts(buf, len as usize) })
}

/// Returns the output buffer `buf` as a slice.
///
/// # Safety
///
/// `buf` must be null or valid for writes of `len` bytes during `'a`.
unsafe fn out_buf<'a>(buf: *mut u8, len: u32) -> Result<&'a mut [u8], Code> {
    if buf.is_null() {
        return Err(code::INVALID_PARAMETER);
    }
    // SAFETY: by the caller.
    Ok(unsafe { core::slice::from_raw_parts_mut(buf, len as usize) })
}

/// Returns the byte count of a read for PSDK, with "no data yet" errors as
/// 0 bytes.
fn read_count(what: &str, r: io::Result<usize>) -> Result<u32, Code> {
    match r {
        Ok(n) => Ok(psdk_len(n)),
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted
            ) =>
        {
            Ok(0)
        }
        Err(e) => Err(io_code(what, &e)),
    }
}

/// Writes `buf` to `channel` once and returns the byte count for PSDK.
///
/// A failed write is an error, as in DJI's sample UART HAL, where `write`
/// returning -1 (`EAGAIN` included) is reported as one. Reported as 0 bytes
/// with success, the data would be lost without a trace (issue #2). `Ok(0)`
/// is an error too, our choice: the sample reports it as 0 bytes, but
/// [`Write::write_all`](io::Write::write_all) treats it as nothing written
/// (`WriteZero`). Interrupted writes are retried, as `write_all` does.
fn write_once<C: Channel>(what: &str, channel: &C, buf: &[u8]) -> Result<u32, Code> {
    loop {
        match channel.write(buf) {
            Ok(0) if !buf.is_empty() => {
                return Err(io_code(what, &io::ErrorKind::WriteZero.into()));
            }
            Ok(n) => return Ok(psdk_len(n)),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(io_code(what, &e)),
        }
    }
}

/// Returns the byte count `n` as PSDK's `u32` length, saturating at
/// `u32::MAX`.
fn psdk_len(n: usize) -> u32 {
    n.try_into().unwrap_or(u32::MAX)
}

/// Reads from the channel behind handle `h` into `buf`, for PSDK's
/// `*ReadData`.
///
/// # Safety
///
/// `buf` must be null or valid for writes of `len` bytes, and `real_len`
/// null or valid for writes, during the call.
unsafe fn channel_read<C: Channel>(
    handles: &Handles<C>,
    what: &str,
    h: *mut c_void,
    buf: *mut u8,
    len: u32,
    real_len: *mut u32,
) -> Result<(), Code> {
    let channel = handles.get(h)?;
    // SAFETY: by the caller.
    let (buf, real_len) = unsafe { (out_buf(buf, len)?, out(real_len)?) };
    *real_len = read_count(what, channel.read(buf))?;
    Ok(())
}

/// Writes `buf` to the channel behind handle `h`, for PSDK's `*WriteData`.
///
/// # Safety
///
/// `buf` must be null or valid for reads of `len` bytes, and `real_len` null
/// or valid for writes, during the call.
unsafe fn channel_write<C: Channel>(
    handles: &Handles<C>,
    what: &str,
    h: *mut c_void,
    buf: *const u8,
    len: u32,
    real_len: *mut u32,
) -> Result<(), Code> {
    let channel = handles.get(h)?;
    // SAFETY: by the caller.
    let (buf, real_len) = unsafe { (in_buf(buf, len)?, out(real_len)?) };
    *real_len = write_once(what, &*channel, buf)?;
    Ok(())
}

fn uart_num(raw: sys::E_DjiHalUartNum) -> Result<UartNum, Code> {
    match raw {
        sys::E_DjiHalUartNum_DJI_HAL_UART_NUM_0 => Ok(UartNum::Uart0),
        sys::E_DjiHalUartNum_DJI_HAL_UART_NUM_1 => Ok(UartNum::Uart1),
        _ => Err(code::INVALID_PARAMETER),
    }
}

/// Returns PSDK's I2C address as a 7-bit address.
#[cfg(psdk_3_13)]
fn seven_bit(address: u16) -> Result<u8, Code> {
    u8::try_from(address)
        .ok()
        .filter(|a| *a <= 0x7f)
        .ok_or_else(|| {
            log::warn!("I2C address {address:#x} is not a 7-bit address");
            code::INVALID_PARAMETER
        })
}

/// Returns the PSDK code for a failed I2C transfer, and logs the error.
#[cfg(psdk_3_13)]
fn i2c_code(what: &str, address: u8, err: &impl embedded_hal::i2c::Error) -> Code {
    log::warn!("{what} at {address:#04x} failed: {err:?}");
    code::SYSTEM_ERROR
}

/// Locks an I2C bus, which embedded-hal uses through `&mut`.
#[cfg(psdk_3_13)]
fn lock<B>(bus: &Mutex<B>) -> std::sync::MutexGuard<'_, B> {
    // A panic in the bus implementation leaves no state of ours behind.
    bus.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Parses the C string `p` as an IPv4 address.
///
/// # Safety
///
/// `p` must be null or a valid NUL-terminated string.
unsafe fn ipv4(p: *const c_char) -> Result<Ipv4Addr, Code> {
    if p.is_null() {
        return Err(code::INVALID_PARAMETER);
    }
    // SAFETY: by the caller.
    let s = unsafe { CStr::from_ptr(p) };
    s.to_str()
        .ok()
        .and_then(|s| s.parse().ok())
        .ok_or(code::INVALID_PARAMETER)
}

fronts! {
    dji_psdk_rs_uart_init, dji_psdk_rs_set_uart_init:
        fn(sys::E_DjiHalUartNum, u32, *mut sys::T_DjiUartHandle);
    dji_psdk_rs_uart_deinit, dji_psdk_rs_set_uart_deinit: fn(sys::T_DjiUartHandle);
    dji_psdk_rs_uart_write, dji_psdk_rs_set_uart_write:
        fn(sys::T_DjiUartHandle, *const u8, u32, *mut u32);
    dji_psdk_rs_uart_read, dji_psdk_rs_set_uart_read:
        fn(sys::T_DjiUartHandle, *mut u8, u32, *mut u32);
    dji_psdk_rs_uart_status, dji_psdk_rs_set_uart_status:
        fn(sys::E_DjiHalUartNum, *mut sys::T_DjiUartStatus);
    #[cfg(psdk_3_13)]
    dji_psdk_rs_uart_device_info, dji_psdk_rs_set_uart_device_info:
        fn(*mut sys::T_DjiHalUartDeviceInfo);

    dji_psdk_rs_usb_bulk_init, dji_psdk_rs_set_usb_bulk_init:
        fn(sys::T_DjiHalUsbBulkInfo, *mut sys::T_DjiUsbBulkHandle);
    dji_psdk_rs_usb_bulk_deinit, dji_psdk_rs_set_usb_bulk_deinit: fn(sys::T_DjiUsbBulkHandle);
    dji_psdk_rs_usb_bulk_write, dji_psdk_rs_set_usb_bulk_write:
        fn(sys::T_DjiUsbBulkHandle, *const u8, u32, *mut u32);
    dji_psdk_rs_usb_bulk_read, dji_psdk_rs_set_usb_bulk_read:
        fn(sys::T_DjiUsbBulkHandle, *mut u8, u32, *mut u32);
    dji_psdk_rs_usb_bulk_device_info, dji_psdk_rs_set_usb_bulk_device_info:
        fn(*mut sys::T_DjiHalUsbBulkDeviceInfo);

    dji_psdk_rs_network_init, dji_psdk_rs_set_network_init:
        fn(*const c_char, *const c_char, *mut sys::T_DjiNetworkHandle);
    dji_psdk_rs_network_deinit, dji_psdk_rs_set_network_deinit: fn(sys::T_DjiNetworkHandle);
    dji_psdk_rs_network_device_info, dji_psdk_rs_set_network_device_info:
        fn(*mut sys::T_DjiHalNetworkDeviceInfo);

    #[cfg(psdk_3_13)]
    dji_psdk_rs_i2c_init, dji_psdk_rs_set_i2c_init:
        fn(sys::T_DjiHalI2cConfig, *mut sys::T_DjiI2cHandle);
    #[cfg(psdk_3_13)]
    dji_psdk_rs_i2c_deinit, dji_psdk_rs_set_i2c_deinit: fn(sys::T_DjiI2cHandle);
    #[cfg(psdk_3_13)]
    dji_psdk_rs_i2c_write, dji_psdk_rs_set_i2c_write:
        fn(sys::T_DjiI2cHandle, u16, *const u8, u32, *mut u32);
    #[cfg(psdk_3_13)]
    dji_psdk_rs_i2c_read, dji_psdk_rs_set_i2c_read:
        fn(sys::T_DjiI2cHandle, u16, *mut u8, u32, *mut u32);
}

// UART

fn uart_state<U: Uart>() -> &'static Installed<U, U::Port> {
    load(&UART)
}

pub(super) fn install_uart<U: Uart>(uart: U) -> Result<()> {
    #[cfg(psdk_3_13)]
    let device_info = uart.usb_device_info();
    store::<U, U::Port>(&UART, uart);
    let handler = sys::T_DjiHalUartHandler {
        UartInit: front(
            dji_psdk_rs_set_uart_init,
            uart_init::<U>,
            dji_psdk_rs_uart_init,
        ),
        UartDeInit: front(
            dji_psdk_rs_set_uart_deinit,
            uart_deinit::<U>,
            dji_psdk_rs_uart_deinit,
        ),
        UartWriteData: front(
            dji_psdk_rs_set_uart_write,
            uart_write::<U>,
            dji_psdk_rs_uart_write,
        ),
        UartReadData: front(
            dji_psdk_rs_set_uart_read,
            uart_read::<U>,
            dji_psdk_rs_uart_read,
        ),
        UartGetStatus: front(
            dji_psdk_rs_set_uart_status,
            uart_status::<U>,
            dji_psdk_rs_uart_status,
        ),
        #[cfg(psdk_3_13)]
        UartGetDeviceInfo: device_info.and(front(
            dji_psdk_rs_set_uart_device_info,
            uart_device_info::<U>,
            dji_psdk_rs_uart_device_info,
        )),
    };
    // SAFETY: PSDK copies the table; the functions stay valid forever.
    check(unsafe { sys::DjiPlatform_RegHalUartHandler(&handler) })
}

unsafe extern "C" fn uart_init<U: Uart>(
    num: sys::E_DjiHalUartNum,
    baud_rate: u32,
    h: *mut sys::T_DjiUartHandle,
) -> Code {
    guard("UartInit", || {
        // SAFETY: PSDK passes a valid out pointer.
        let h = unsafe { out(h)? };
        let num = uart_num(num)?;
        let uart = uart_state::<U>();
        let port = uart
            .imp
            .open(num, baud_rate)
            .map_err(|e| io_code(&format!("opening {num:?} at {baud_rate} baud"), &e))?;
        *h = uart.handles.open(port);
        Ok(())
    })
}

unsafe extern "C" fn uart_deinit<U: Uart>(h: sys::T_DjiUartHandle) -> Code {
    guard("UartDeInit", || {
        let uart = uart_state::<U>();
        uart.handles.close(h)
    })
}

unsafe extern "C" fn uart_write<U: Uart>(
    h: sys::T_DjiUartHandle,
    buf: *const u8,
    len: u32,
    real_len: *mut u32,
) -> Code {
    guard("UartWriteData", || {
        let uart = uart_state::<U>();
        // SAFETY: PSDK passes valid buffers.
        unsafe { channel_write(&uart.handles, "UART write", h, buf, len, real_len) }
    })
}

unsafe extern "C" fn uart_read<U: Uart>(
    h: sys::T_DjiUartHandle,
    buf: *mut u8,
    len: u32,
    real_len: *mut u32,
) -> Code {
    guard("UartReadData", || {
        let uart = uart_state::<U>();
        // SAFETY: PSDK passes valid buffers.
        unsafe { channel_read(&uart.handles, "UART read", h, buf, len, real_len) }
    })
}

unsafe extern "C" fn uart_status<U: Uart>(
    num: sys::E_DjiHalUartNum,
    status: *mut sys::T_DjiUartStatus,
) -> Code {
    guard("UartGetStatus", || {
        // SAFETY: PSDK passes a valid out pointer.
        let status = unsafe { out(status)? };
        let uart = uart_state::<U>();
        status.isConnect = uart.imp.is_connected(uart_num(num)?);
        Ok(())
    })
}

#[cfg(psdk_3_13)]
unsafe extern "C" fn uart_device_info<U: Uart>(info: *mut sys::T_DjiHalUartDeviceInfo) -> Code {
    guard("UartGetDeviceInfo", || {
        // SAFETY: PSDK passes a valid out pointer.
        let info = unsafe { out(info)? };
        let uart = uart_state::<U>();
        let id = uart.imp.usb_device_info().ok_or(code::NONSUPPORT)?;
        info.vid = id.vid;
        info.pid = id.pid;
        Ok(())
    })
}

// USB bulk

fn usb_bulk_state<B: UsbBulk>() -> &'static Installed<B, B::Channel> {
    load(&USB_BULK)
}

pub(super) fn install_usb_bulk<B: UsbBulk>(usb_bulk: B) -> Result<()> {
    store::<B, B::Channel>(&USB_BULK, usb_bulk);
    let handler = sys::T_DjiHalUsbBulkHandler {
        UsbBulkInit: front(
            dji_psdk_rs_set_usb_bulk_init,
            usb_bulk_init::<B>,
            dji_psdk_rs_usb_bulk_init,
        ),
        UsbBulkDeInit: front(
            dji_psdk_rs_set_usb_bulk_deinit,
            usb_bulk_deinit::<B>,
            dji_psdk_rs_usb_bulk_deinit,
        ),
        UsbBulkWriteData: front(
            dji_psdk_rs_set_usb_bulk_write,
            usb_bulk_write::<B>,
            dji_psdk_rs_usb_bulk_write,
        ),
        UsbBulkReadData: front(
            dji_psdk_rs_set_usb_bulk_read,
            usb_bulk_read::<B>,
            dji_psdk_rs_usb_bulk_read,
        ),
        UsbBulkGetDeviceInfo: front(
            dji_psdk_rs_set_usb_bulk_device_info,
            usb_bulk_device_info::<B>,
            dji_psdk_rs_usb_bulk_device_info,
        ),
    };
    // SAFETY: PSDK copies the table; the functions stay valid forever.
    check(unsafe { sys::DjiPlatform_RegHalUsbBulkHandler(&handler) })
}

fn channel_from_sys(c: sys::T_DjiHalUsbBulkChannelInfo) -> UsbBulkChannelInfo {
    UsbBulkChannelInfo {
        interface: c.interfaceNum,
        endpoint_in: c.endPointIn,
        endpoint_out: c.endPointOut,
    }
}

fn channel_to_sys(c: UsbBulkChannelInfo) -> sys::T_DjiHalUsbBulkChannelInfo {
    sys::T_DjiHalUsbBulkChannelInfo {
        interfaceNum: c.interface,
        endPointIn: c.endpoint_in,
        endPointOut: c.endpoint_out,
    }
}

unsafe extern "C" fn usb_bulk_init<B: UsbBulk>(
    info: sys::T_DjiHalUsbBulkInfo,
    h: *mut sys::T_DjiUsbBulkHandle,
) -> Code {
    guard("UsbBulkInit", || {
        // SAFETY: PSDK passes a valid out pointer.
        let h = unsafe { out(h)? };
        let channel = channel_from_sys(info.channelInfo);
        let host = info.isUsbHost.then_some(UsbId {
            vid: info.vid,
            pid: info.pid,
        });
        let usb = usb_bulk_state::<B>();
        let ch = usb
            .imp
            .open(channel, host)
            .map_err(|e| io_code(&format!("opening USB bulk channel {channel:?}"), &e))?;
        *h = usb.handles.open(ch);
        Ok(())
    })
}

unsafe extern "C" fn usb_bulk_deinit<B: UsbBulk>(h: sys::T_DjiUsbBulkHandle) -> Code {
    guard("UsbBulkDeInit", || {
        let usb = usb_bulk_state::<B>();
        usb.handles.close(h)
    })
}

unsafe extern "C" fn usb_bulk_write<B: UsbBulk>(
    h: sys::T_DjiUsbBulkHandle,
    buf: *const u8,
    len: u32,
    real_len: *mut u32,
) -> Code {
    guard("UsbBulkWriteData", || {
        let usb = usb_bulk_state::<B>();
        // SAFETY: PSDK passes valid buffers.
        unsafe { channel_write(&usb.handles, "USB bulk write", h, buf, len, real_len) }
    })
}

unsafe extern "C" fn usb_bulk_read<B: UsbBulk>(
    h: sys::T_DjiUsbBulkHandle,
    buf: *mut u8,
    len: u32,
    real_len: *mut u32,
) -> Code {
    guard("UsbBulkReadData", || {
        let usb = usb_bulk_state::<B>();
        // SAFETY: PSDK passes valid buffers.
        unsafe { channel_read(&usb.handles, "USB bulk read", h, buf, len, real_len) }
    })
}

unsafe extern "C" fn usb_bulk_device_info<B: UsbBulk>(
    info: *mut sys::T_DjiHalUsbBulkDeviceInfo,
) -> Code {
    guard("UsbBulkGetDeviceInfo", || {
        // SAFETY: PSDK passes a valid out pointer.
        let info = unsafe { out(info)? };
        let usb = usb_bulk_state::<B>();
        let d = usb.imp.device_info();
        info.vid = d.id.vid;
        info.pid = d.id.pid;
        // PSDK before 3.13 has only two channels.
        for (slot, ch) in info.channelInfo.iter_mut().zip(d.channels) {
            *slot = channel_to_sys(ch);
        }
        Ok(())
    })
}

// Network

fn network_state<N: Network>() -> &'static Installed<N, N::Link> {
    load(&NETWORK)
}

pub(super) fn install_network<N: Network>(network: N) -> Result<()> {
    store::<N, N::Link>(&NETWORK, network);
    let handler = sys::T_DjiHalNetworkHandler {
        NetworkInit: front(
            dji_psdk_rs_set_network_init,
            network_init::<N>,
            dji_psdk_rs_network_init,
        ),
        NetworkDeInit: front(
            dji_psdk_rs_set_network_deinit,
            network_deinit::<N>,
            dji_psdk_rs_network_deinit,
        ),
        NetworkGetDeviceInfo: front(
            dji_psdk_rs_set_network_device_info,
            network_device_info::<N>,
            dji_psdk_rs_network_device_info,
        ),
    };
    // SAFETY: PSDK copies the table; the functions stay valid forever.
    check(unsafe { sys::DjiPlatform_RegHalNetworkHandler(&handler) })
}

unsafe extern "C" fn network_init<N: Network>(
    ip: *const c_char,
    netmask: *const c_char,
    h: *mut sys::T_DjiNetworkHandle,
) -> Code {
    guard("NetworkInit", || {
        // SAFETY: PSDK passes valid strings and an out pointer.
        let (ip, netmask, h) = unsafe { (ipv4(ip)?, ipv4(netmask)?, out(h)?) };
        let network = network_state::<N>();
        let link = network
            .imp
            .init(ip, netmask)
            .map_err(|e| io_code(&format!("configuring network {ip}/{netmask}"), &e))?;
        *h = network.handles.open(link);
        Ok(())
    })
}

unsafe extern "C" fn network_deinit<N: Network>(h: sys::T_DjiNetworkHandle) -> Code {
    guard("NetworkDeInit", || {
        let network = network_state::<N>();
        network.handles.close(h)
    })
}

unsafe extern "C" fn network_device_info<N: Network>(
    info: *mut sys::T_DjiHalNetworkDeviceInfo,
) -> Code {
    guard("NetworkGetDeviceInfo", || {
        // SAFETY: PSDK passes a valid out pointer.
        let info = unsafe { out(info)? };
        let network = network_state::<N>();
        let id = network.imp.adapter();
        info.usbNetAdapter.vid = id.vid;
        info.usbNetAdapter.pid = id.pid;
        Ok(())
    })
}

// I2C

#[cfg(psdk_3_13)]
fn i2c_state<I: I2c>() -> &'static Installed<I, Mutex<I::Bus>> {
    load(&I2C)
}

#[cfg(psdk_3_13)]
pub(super) fn install_i2c<I: I2c>(i2c: I) -> Result<()> {
    store::<I, Mutex<I::Bus>>(&I2C, i2c);
    let handler = sys::T_DjiHalI2cHandler {
        I2cInit: front(
            dji_psdk_rs_set_i2c_init,
            i2c_init::<I>,
            dji_psdk_rs_i2c_init,
        ),
        I2cDeInit: front(
            dji_psdk_rs_set_i2c_deinit,
            i2c_deinit::<I>,
            dji_psdk_rs_i2c_deinit,
        ),
        I2cWriteData: front(
            dji_psdk_rs_set_i2c_write,
            i2c_write::<I>,
            dji_psdk_rs_i2c_write,
        ),
        I2cReadData: front(
            dji_psdk_rs_set_i2c_read,
            i2c_read::<I>,
            dji_psdk_rs_i2c_read,
        ),
    };
    // SAFETY: PSDK copies the table; the functions stay valid forever.
    check(unsafe { sys::DjiPlatform_RegHalI2cHandler(&handler) })
}

#[cfg(psdk_3_13)]
unsafe extern "C" fn i2c_init<I: I2c>(
    config: sys::T_DjiHalI2cConfig,
    h: *mut sys::T_DjiI2cHandle,
) -> Code {
    guard("I2cInit", || {
        // SAFETY: PSDK passes a valid out pointer.
        let h = unsafe { out(h)? };
        let config = I2cConfig {
            speed: config.i2cSpeed,
            address: config.devAddress,
        };
        let i2c = i2c_state::<I>();
        let bus = i2c
            .imp
            .open(config)
            .map_err(|e| io_code(&format!("opening I2C bus {config:?}"), &e))?;
        *h = i2c.handles.open(Mutex::new(bus));
        Ok(())
    })
}

#[cfg(psdk_3_13)]
unsafe extern "C" fn i2c_deinit<I: I2c>(h: sys::T_DjiI2cHandle) -> Code {
    guard("I2cDeInit", || {
        let i2c = i2c_state::<I>();
        i2c.handles.close(h)
    })
}

#[cfg(psdk_3_13)]
unsafe extern "C" fn i2c_write<I: I2c>(
    h: sys::T_DjiI2cHandle,
    address: u16,
    buf: *const u8,
    len: u32,
    real_len: *mut u32,
) -> Code {
    guard("I2cWriteData", || {
        let i2c = i2c_state::<I>();
        let bus = i2c.handles.get(h)?;
        // SAFETY: PSDK passes valid buffers.
        let (buf, real_len) = unsafe { (in_buf(buf, len)?, out(real_len)?) };
        let address = seven_bit(address)?;
        embedded_hal::i2c::I2c::write(&mut *lock(&bus), address, buf)
            .map_err(|e| i2c_code("I2C write", address, &e))?;
        // embedded-hal transfers all bytes or fails.
        *real_len = len;
        Ok(())
    })
}

#[cfg(psdk_3_13)]
unsafe extern "C" fn i2c_read<I: I2c>(
    h: sys::T_DjiI2cHandle,
    address: u16,
    buf: *mut u8,
    len: u32,
    real_len: *mut u32,
) -> Code {
    guard("I2cReadData", || {
        let i2c = i2c_state::<I>();
        let bus = i2c.handles.get(h)?;
        // SAFETY: PSDK passes valid buffers.
        let (buf, real_len) = unsafe { (out_buf(buf, len)?, out(real_len)?) };
        let address = seven_bit(address)?;
        embedded_hal::i2c::I2c::read(&mut *lock(&bus), address, buf)
            .map_err(|e| i2c_code("I2C read", address, &e))?;
        // embedded-hal transfers all bytes or fails.
        *real_len = len;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    //! Channel I/O through local handles. The statics are not touched, so
    //! the tests do not interfere with an installed platform.

    use std::collections::VecDeque;
    use std::io::{Read, Write};
    use std::sync::Mutex;

    use super::*;

    #[derive(Default)]
    struct Loopback(Mutex<Vec<u8>>);

    impl Read for &Loopback {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let mut data = self.0.lock().unwrap();
            if data.is_empty() {
                return Err(io::ErrorKind::WouldBlock.into());
            }
            let n = buf.len().min(data.len());
            buf[..n].copy_from_slice(&data[..n]);
            data.drain(..n);
            Ok(n)
        }
    }

    impl Write for &Loopback {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// Reads and writes through a handle reach the channel, and a read with
    /// nothing to read reports 0 bytes instead of an error (`WouldBlock`).
    #[test]
    fn channel_io_through_handles() {
        let handles = Handles::new();
        let h = handles.open(Loopback::default());
        let mut buf = [0u8; 8];
        let mut n = 0;
        // SAFETY: the buffers and out pointers are valid for each call.
        unsafe {
            assert_eq!(
                channel_read(&handles, "read", h, buf.as_mut_ptr(), 8, &mut n),
                Ok(())
            );
            assert_eq!(n, 0);
            assert_eq!(
                channel_write(&handles, "write", h, b"abc".as_ptr(), 3, &mut n),
                Ok(())
            );
            assert_eq!(n, 3);
            assert_eq!(
                channel_read(&handles, "read", h, buf.as_mut_ptr(), 8, &mut n),
                Ok(())
            );
            assert_eq!(&buf[..n as usize], b"abc");
        }
    }

    /// A channel whose writes return the given results in turn.
    struct Scripted(Mutex<VecDeque<io::Result<usize>>>);

    impl Read for &Scripted {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Ok(0)
        }
    }

    impl Write for &Scripted {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().pop_front().unwrap()
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// A write that transfers nothing is an error to PSDK, not 0 bytes with
    /// success (issue #2). An interrupted write is retried, and a partial
    /// write reports its count.
    #[test]
    fn write_that_transfers_nothing_is_an_error() {
        let write = |results: Vec<io::Result<usize>>| {
            let handles = Handles::new();
            let h = handles.open(Scripted(Mutex::new(results.into())));
            let mut n = 0;
            // SAFETY: the buffer and the out pointer are valid for the call.
            let r = unsafe { channel_write(&handles, "write", h, b"abc".as_ptr(), 3, &mut n) };
            r.map(|()| n)
        };
        assert!(write(vec![Err(io::ErrorKind::WouldBlock.into())]).is_err());
        assert!(write(vec![Err(io::ErrorKind::TimedOut.into())]).is_err());
        assert!(write(vec![Ok(0)]).is_err());
        assert_eq!(
            write(vec![Err(io::ErrorKind::Interrupted.into()), Ok(3)]),
            Ok(3)
        );
        // Passed on, not completed by writing again as `write_all` does,
        // which could block.
        assert_eq!(write(vec![Ok(2)]), Ok(2));
    }
}
