//! Hardware links for standard Linux devices.
//!
//! Device paths and USB IDs are parameters, as they differ between boards.
//! There is no [`Network`](super::Network) implementation, as configuring
//! network interfaces is the system's job. For [`I2c`](super::I2c), an
//! implementation can return `linux_embedded_hal::I2cdev` as its bus.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use serialport::TTYPort;

use super::{
    USB_BULK_CHANNELS, Uart, UartNum, UsbBulk, UsbBulkChannelInfo, UsbBulkDeviceInfo, UsbId,
};

// ---- UART ------------------------------------------------------------------

/// Serial ports (`/dev/tty*`), opened with the [`serialport`] crate.
///
/// Ports are opened exclusively, so no other program can use a port at the
/// same time.
#[derive(Debug, Clone)]
pub struct LinuxUart {
    uart0: PathBuf,
    uart1: Option<PathBuf>,
    usb_device: Option<UsbId>,
}

impl LinuxUart {
    /// Creates a UART link with `uart0`, such as `/dev/ttyUSB0`, as the main
    /// port.
    pub fn new(uart0: impl Into<PathBuf>) -> Self {
        Self {
            uart0: uart0.into(),
            uart1: None,
            usb_device: None,
        }
    }

    /// Sets the port for [`UartNum::Uart1`], such as `/dev/ttyACM0`.
    pub fn uart1(mut self, path: impl Into<PathBuf>) -> Self {
        self.uart1 = Some(path.into());
        self
    }

    /// Sets the USB ID that [`Uart::usb_device_info`] returns.
    pub fn usb_device(mut self, id: UsbId) -> Self {
        self.usb_device = Some(id);
        self
    }
}

impl Uart for LinuxUart {
    type Port = SerialPort;

    fn open(&self, num: UartNum, baud_rate: u32) -> io::Result<SerialPort> {
        let path = match num {
            UartNum::Uart0 => &self.uart0,
            UartNum::Uart1 => self.uart1.as_ref().ok_or_else(|| {
                io::Error::new(io::ErrorKind::NotFound, "no path configured for UART1")
            })?,
        };
        // A zero timeout makes reads return at once when there is no data,
        // since PSDK polls. 8N1 without flow control is serialport's default.
        let port = serialport::new(path.to_string_lossy(), baud_rate)
            .timeout(Duration::ZERO)
            .open_native()?;
        Ok(SerialPort(Mutex::new(port)))
    }

    fn usb_device_info(&self) -> Option<UsbId> {
        self.usb_device
    }
}

/// An open serial port. Reads return at once when there is no data.
// Reads return at once, so reads and writes can share one lock without
// holding each other up for long.
#[derive(Debug)]
pub struct SerialPort(Mutex<TTYPort>);

impl SerialPort {
    fn port(&self) -> std::sync::MutexGuard<'_, TTYPort> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Read for &SerialPort {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.port().read(buf)
    }
}

impl Write for &SerialPort {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.port().write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.port().flush()
    }
}

// ---- USB bulk --------------------------------------------------------------

/// One USB bulk channel of a FunctionFS gadget: its descriptor values and
/// the endpoint files under the FunctionFS mount.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FfsChannel {
    pub info: UsbBulkChannelInfo,
    /// Endpoint file for data to the aircraft, e.g. `/dev/usb-ffs/bulk1/ep1`.
    pub write_endpoint: PathBuf,
    /// Endpoint file for data from the aircraft, e.g. `/dev/usb-ffs/bulk1/ep2`.
    pub read_endpoint: PathBuf,
}

/// USB bulk in device mode, through Linux
/// [FunctionFS](https://docs.kernel.org/usb/functionfs.html).
///
/// The USB gadget must already be set up: configured in configfs, with
/// FunctionFS mounted and the descriptors written. Host mode is not
/// supported. For it, implement [`UsbBulk`] yourself.
///
/// # Examples
///
/// ```
/// use dji_psdk::platform::linux::{FfsChannel, LinuxUsbBulk};
/// use dji_psdk::platform::{UsbBulkChannelInfo, UsbId};
///
/// // The IDs and addresses are those of your gadget's descriptors.
/// let usb_bulk = LinuxUsbBulk::new(UsbId { vid: 0x1234, pid: 0x5678 }).channel(FfsChannel {
///     info: UsbBulkChannelInfo { interface: 2, endpoint_in: 0x81, endpoint_out: 0x01 },
///     write_endpoint: "/dev/usb-ffs/bulk1/ep1".into(),
///     read_endpoint: "/dev/usb-ffs/bulk1/ep2".into(),
/// });
/// ```
#[derive(Debug, Clone)]
pub struct LinuxUsbBulk {
    id: UsbId,
    channels: Vec<FfsChannel>,
}

impl LinuxUsbBulk {
    /// Creates a link for a gadget with the USB ID `id`.
    pub fn new(id: UsbId) -> Self {
        Self {
            id,
            channels: Vec::new(),
        }
    }

    /// Adds the next channel, in PSDK's channel order.
    ///
    /// # Panics
    ///
    /// Panics if more than [`USB_BULK_CHANNELS`] channels are added.
    pub fn channel(mut self, channel: FfsChannel) -> Self {
        assert!(
            self.channels.len() < USB_BULK_CHANNELS,
            "this PSDK version supports at most {USB_BULK_CHANNELS} USB bulk channels"
        );
        self.channels.push(channel);
        self
    }
}

impl UsbBulk for LinuxUsbBulk {
    type Channel = FfsEndpoints;

    fn open(&self, channel: UsbBulkChannelInfo, host: Option<UsbId>) -> io::Result<FfsEndpoints> {
        if host.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "LinuxUsbBulk supports device mode only; implement UsbBulk for host mode",
            ));
        }
        let ch = self
            .channels
            .iter()
            .find(|c| c.info.interface == channel.interface)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!(
                        "no USB bulk channel configured for interface {}",
                        channel.interface
                    ),
                )
            })?;
        let open = |p: &Path| File::options().read(true).write(true).open(p);
        Ok(FfsEndpoints {
            write: open(&ch.write_endpoint)?,
            read: open(&ch.read_endpoint)?,
        })
    }

    fn device_info(&self) -> UsbBulkDeviceInfo {
        let mut channels = [UsbBulkChannelInfo::default(); 3];
        for (slot, ch) in channels.iter_mut().zip(&self.channels) {
            *slot = ch.info;
        }
        UsbBulkDeviceInfo {
            id: self.id,
            channels,
        }
    }
}

/// The open endpoint files of a FunctionFS channel. Reads block until data
/// arrives.
#[derive(Debug)]
pub struct FfsEndpoints {
    write: File,
    read: File,
}

impl Read for &FfsEndpoints {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        (&self.read).read(buf)
    }
}

impl Write for &FfsEndpoints {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        (&self.write).write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        (&self.write).flush()
    }
}
