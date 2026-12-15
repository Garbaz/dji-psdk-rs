//! Hardware-link traits and the C trampolines that call them.

use core::any::Any;
use core::ffi::{CStr, c_char, c_void};
use std::io;
use std::net::Ipv4Addr;
use std::sync::OnceLock;
#[cfg(psdk_3_13)]
use std::sync::{Mutex, PoisonError};

use self::shared::Shared;
use super::io_code;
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
/// PSDK only learns how many bytes were transferred. `Ok(0)`,
/// [`WouldBlock`](io::ErrorKind::WouldBlock),
/// [`TimedOut`](io::ErrorKind::TimedOut) and
/// [`Interrupted`](io::ErrorKind::Interrupted) all reach it as 0 bytes.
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
// static and the trampolines are generic over its type. Handles are boxed
// objects whose lifetime PSDK controls, as with C implementations: created by
// the *Init function, freed by the matching *DeInit.

type Slot = OnceLock<Box<dyn Any + Send + Sync>>;

static UART: Slot = OnceLock::new();
static USB_BULK: Slot = OnceLock::new();
static NETWORK: Slot = OnceLock::new();
#[cfg(psdk_3_13)]
static I2C: Slot = OnceLock::new();

fn store<T: Send + Sync + 'static>(slot: &Slot, value: T) {
    if slot.set(Box::new(value)).is_err() {
        unreachable!("Platform::install runs once");
    }
}

fn load<T: 'static>(slot: &'static Slot) -> &'static T {
    slot.get()
        .and_then(|b| b.downcast_ref())
        .expect("platform implementation not installed")
}

fn into_handle<T>(value: T) -> *mut c_void {
    Box::into_raw(Box::new(value)).cast()
}

/// Returns the value behind handle `h`.
///
/// # Safety
///
/// `h` must be null or come from `into_handle::<T>`, and must not be
/// released during `'a`.
unsafe fn handle<'a, T>(h: *mut c_void) -> Result<&'a T, Code> {
    // SAFETY: by the caller.
    unsafe { h.cast::<T>().as_ref() }.ok_or(code::INVALID_PARAMETER)
}

/// Drops the value behind handle `h`.
///
/// # Safety
///
/// As for [`handle`]. `h` is invalid afterwards.
unsafe fn release<T>(h: *mut c_void) -> Result<(), Code> {
    if h.is_null() {
        return Err(code::INVALID_PARAMETER);
    }
    // SAFETY: by the caller.
    drop(unsafe { Box::from_raw(h.cast::<T>()) });
    Ok(())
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

/// Returns the byte count of a read or write for PSDK, with "no data yet"
/// errors as 0 bytes.
fn transferred(what: &str, r: io::Result<usize>) -> Result<u32, Code> {
    match r {
        Ok(n) => Ok(n.try_into().unwrap_or(u32::MAX)),
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
            ) =>
        {
            Ok(0)
        }
        Err(e) if e.kind() == io::ErrorKind::Interrupted => Ok(0),
        Err(e) => Err(io_code(what, &e)),
    }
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

// UART

pub(super) fn install_uart<U: Uart>(uart: U) -> Result<()> {
    #[cfg(psdk_3_13)]
    let device_info = uart.usb_device_info();
    store(&UART, uart);
    let handler = sys::T_DjiHalUartHandler {
        UartInit: Some(uart_init::<U>),
        UartDeInit: Some(uart_deinit::<U>),
        UartWriteData: Some(uart_write::<U>),
        UartReadData: Some(uart_read::<U>),
        UartGetStatus: Some(uart_status::<U>),
        #[cfg(psdk_3_13)]
        UartGetDeviceInfo: device_info.map(|_| uart_device_info::<U> as _),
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
        let port = load::<U>(&UART)
            .open(num, baud_rate)
            .map_err(|e| io_code(&format!("opening {num:?} at {baud_rate} baud"), &e))?;
        *h = into_handle(port);
        Ok(())
    })
}

unsafe extern "C" fn uart_deinit<U: Uart>(h: sys::T_DjiUartHandle) -> Code {
    // SAFETY: created by `uart_init`; PSDK closes each handle once.
    guard("UartDeInit", || unsafe { release::<U::Port>(h) })
}

unsafe extern "C" fn uart_write<U: Uart>(
    h: sys::T_DjiUartHandle,
    buf: *const u8,
    len: u32,
    real_len: *mut u32,
) -> Code {
    guard("UartWriteData", || {
        // SAFETY: PSDK passes an open handle and valid buffers.
        let (port, buf, real_len) =
            unsafe { (handle::<U::Port>(h)?, in_buf(buf, len)?, out(real_len)?) };
        *real_len = transferred("UART write", port.write(buf))?;
        Ok(())
    })
}

unsafe extern "C" fn uart_read<U: Uart>(
    h: sys::T_DjiUartHandle,
    buf: *mut u8,
    len: u32,
    real_len: *mut u32,
) -> Code {
    guard("UartReadData", || {
        // SAFETY: PSDK passes an open handle and valid buffers.
        let (port, buf, real_len) =
            unsafe { (handle::<U::Port>(h)?, out_buf(buf, len)?, out(real_len)?) };
        *real_len = transferred("UART read", port.read(buf))?;
        Ok(())
    })
}

unsafe extern "C" fn uart_status<U: Uart>(
    num: sys::E_DjiHalUartNum,
    status: *mut sys::T_DjiUartStatus,
) -> Code {
    guard("UartGetStatus", || {
        // SAFETY: PSDK passes a valid out pointer.
        let status = unsafe { out(status)? };
        status.isConnect = load::<U>(&UART).is_connected(uart_num(num)?);
        Ok(())
    })
}

#[cfg(psdk_3_13)]
unsafe extern "C" fn uart_device_info<U: Uart>(info: *mut sys::T_DjiHalUartDeviceInfo) -> Code {
    guard("UartGetDeviceInfo", || {
        // SAFETY: PSDK passes a valid out pointer.
        let info = unsafe { out(info)? };
        let id = load::<U>(&UART).usb_device_info().ok_or(code::NONSUPPORT)?;
        info.vid = id.vid;
        info.pid = id.pid;
        Ok(())
    })
}

// USB bulk

pub(super) fn install_usb_bulk<B: UsbBulk>(usb_bulk: B) -> Result<()> {
    store(&USB_BULK, usb_bulk);
    let handler = sys::T_DjiHalUsbBulkHandler {
        UsbBulkInit: Some(usb_bulk_init::<B>),
        UsbBulkDeInit: Some(usb_bulk_deinit::<B>),
        UsbBulkWriteData: Some(usb_bulk_write::<B>),
        UsbBulkReadData: Some(usb_bulk_read::<B>),
        UsbBulkGetDeviceInfo: Some(usb_bulk_device_info::<B>),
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
        let ch = load::<B>(&USB_BULK)
            .open(channel, host)
            .map_err(|e| io_code(&format!("opening USB bulk channel {channel:?}"), &e))?;
        *h = into_handle(ch);
        Ok(())
    })
}

unsafe extern "C" fn usb_bulk_deinit<B: UsbBulk>(h: sys::T_DjiUsbBulkHandle) -> Code {
    // SAFETY: created by `usb_bulk_init`; PSDK closes each handle once.
    guard("UsbBulkDeInit", || unsafe { release::<B::Channel>(h) })
}

unsafe extern "C" fn usb_bulk_write<B: UsbBulk>(
    h: sys::T_DjiUsbBulkHandle,
    buf: *const u8,
    len: u32,
    real_len: *mut u32,
) -> Code {
    guard("UsbBulkWriteData", || {
        // SAFETY: PSDK passes an open handle and valid buffers.
        let (ch, buf, real_len) =
            unsafe { (handle::<B::Channel>(h)?, in_buf(buf, len)?, out(real_len)?) };
        *real_len = transferred("USB bulk write", ch.write(buf))?;
        Ok(())
    })
}

unsafe extern "C" fn usb_bulk_read<B: UsbBulk>(
    h: sys::T_DjiUsbBulkHandle,
    buf: *mut u8,
    len: u32,
    real_len: *mut u32,
) -> Code {
    guard("UsbBulkReadData", || {
        // SAFETY: PSDK passes an open handle and valid buffers.
        let (ch, buf, real_len) =
            unsafe { (handle::<B::Channel>(h)?, out_buf(buf, len)?, out(real_len)?) };
        *real_len = transferred("USB bulk read", ch.read(buf))?;
        Ok(())
    })
}

unsafe extern "C" fn usb_bulk_device_info<B: UsbBulk>(
    info: *mut sys::T_DjiHalUsbBulkDeviceInfo,
) -> Code {
    guard("UsbBulkGetDeviceInfo", || {
        // SAFETY: PSDK passes a valid out pointer.
        let info = unsafe { out(info)? };
        let d = load::<B>(&USB_BULK).device_info();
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

pub(super) fn install_network<N: Network>(network: N) -> Result<()> {
    store(&NETWORK, network);
    let handler = sys::T_DjiHalNetworkHandler {
        NetworkInit: Some(network_init::<N>),
        NetworkDeInit: Some(network_deinit::<N>),
        NetworkGetDeviceInfo: Some(network_device_info::<N>),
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
        let link = load::<N>(&NETWORK)
            .init(ip, netmask)
            .map_err(|e| io_code(&format!("configuring network {ip}/{netmask}"), &e))?;
        *h = into_handle(link);
        Ok(())
    })
}

unsafe extern "C" fn network_deinit<N: Network>(h: sys::T_DjiNetworkHandle) -> Code {
    // SAFETY: created by `network_init`; PSDK closes each handle once.
    guard("NetworkDeInit", || unsafe { release::<N::Link>(h) })
}

unsafe extern "C" fn network_device_info<N: Network>(
    info: *mut sys::T_DjiHalNetworkDeviceInfo,
) -> Code {
    guard("NetworkGetDeviceInfo", || {
        // SAFETY: PSDK passes a valid out pointer.
        let info = unsafe { out(info)? };
        let id = load::<N>(&NETWORK).adapter();
        info.usbNetAdapter.vid = id.vid;
        info.usbNetAdapter.pid = id.pid;
        Ok(())
    })
}

// I2C

#[cfg(psdk_3_13)]
pub(super) fn install_i2c<I: I2c>(i2c: I) -> Result<()> {
    store(&I2C, i2c);
    let handler = sys::T_DjiHalI2cHandler {
        I2cInit: Some(i2c_init::<I>),
        I2cDeInit: Some(i2c_deinit::<I>),
        I2cWriteData: Some(i2c_write::<I>),
        I2cReadData: Some(i2c_read::<I>),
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
        let bus = load::<I>(&I2C)
            .open(config)
            .map_err(|e| io_code(&format!("opening I2C bus {config:?}"), &e))?;
        *h = into_handle(Mutex::new(bus));
        Ok(())
    })
}

#[cfg(psdk_3_13)]
unsafe extern "C" fn i2c_deinit<I: I2c>(h: sys::T_DjiI2cHandle) -> Code {
    // SAFETY: created by `i2c_init`; PSDK closes each handle once.
    guard("I2cDeInit", || unsafe { release::<Mutex<I::Bus>>(h) })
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
        // SAFETY: PSDK passes an open handle and valid buffers.
        let (bus, buf, real_len) = unsafe {
            (
                handle::<Mutex<I::Bus>>(h)?,
                in_buf(buf, len)?,
                out(real_len)?,
            )
        };
        let address = seven_bit(address)?;
        embedded_hal::i2c::I2c::write(&mut *lock(bus), address, buf)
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
        // SAFETY: PSDK passes an open handle and valid buffers.
        let (bus, buf, real_len) = unsafe {
            (
                handle::<Mutex<I::Bus>>(h)?,
                out_buf(buf, len)?,
                out(real_len)?,
            )
        };
        let address = seven_bit(address)?;
        embedded_hal::i2c::I2c::read(&mut *lock(bus), address, buf)
            .map_err(|e| i2c_code("I2C read", address, &e))?;
        // embedded-hal transfers all bytes or fails.
        *real_len = len;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    //! Trampolines called directly with a mock channel. They do not touch
    //! the statics, so they do not interfere with an installed platform.

    use core::ptr;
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

    struct MockUsb;

    impl UsbBulk for MockUsb {
        type Channel = Loopback;
        fn open(&self, _: UsbBulkChannelInfo, _: Option<UsbId>) -> io::Result<Loopback> {
            Ok(Loopback::default())
        }
        fn device_info(&self) -> UsbBulkDeviceInfo {
            UsbBulkDeviceInfo::default()
        }
    }

    /// A handle given to PSDK leads back to the channel until deinit releases
    /// it, null handles are rejected, and a read with nothing to read reports 0
    /// bytes instead of an error (`WouldBlock`).
    #[test]
    fn channel_trampolines_round_trip() {
        let h = into_handle(Loopback::default());
        let mut buf = [0u8; 8];
        let mut n = 0;
        // SAFETY: `h` is live until its deinit, and the buffers and out
        // pointers are valid for each call. The null handles are rejected.
        unsafe {
            // Nothing to read yet: success with 0 bytes.
            assert_eq!(
                usb_bulk_read::<MockUsb>(h, buf.as_mut_ptr(), 8, &mut n),
                code::SUCCESS
            );
            assert_eq!(n, 0);
            assert_eq!(
                usb_bulk_write::<MockUsb>(h, b"abc".as_ptr(), 3, &mut n),
                code::SUCCESS
            );
            assert_eq!(n, 3);
            assert_eq!(
                usb_bulk_read::<MockUsb>(h, buf.as_mut_ptr(), 8, &mut n),
                code::SUCCESS
            );
            assert_eq!(&buf[..n as usize], b"abc");
            assert_eq!(usb_bulk_deinit::<MockUsb>(h), code::SUCCESS);
            assert_eq!(
                usb_bulk_deinit::<MockUsb>(ptr::null_mut()),
                code::INVALID_PARAMETER
            );
            assert_eq!(
                usb_bulk_read::<MockUsb>(ptr::null_mut(), buf.as_mut_ptr(), 8, &mut n),
                code::INVALID_PARAMETER
            );
        }
    }
}
