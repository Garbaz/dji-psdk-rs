//! Default implementations of the hardware links for standard Linux devices.
//!
//! Device paths and IDs are configuration, since they differ between boards
//! and setups. There are no defaults for [`Network`](super::Network) and
//! [`I2c`](super::I2c): configuring network interfaces is the system's job,
//! and the I2C link is board specific.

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

/// Serial ports (`/dev/tty*`) via the [`serialport`] crate.
///
/// Ports are opened exclusively, so a second PSDK program cannot open the
/// same port and interleave its traffic with ours.
#[derive(Debug, Clone)]
pub struct LinuxUart {
    uart0: PathBuf,
    uart1: Option<PathBuf>,
    usb_device: Option<UsbId>,
}

impl LinuxUart {
    /// Uses `uart0` (e.g. `/dev/ttyUSB0`) as the main link.
    pub fn new(uart0: impl Into<PathBuf>) -> Self {
        Self {
            uart0: uart0.into(),
            uart1: None,
            usb_device: None,
        }
    }

    /// Sets the second port, a USB virtual serial port (e.g. `/dev/ttyACM0`)
    /// that only the M300/M350 RTK extension port uses.
    pub fn uart1(mut self, path: impl Into<PathBuf>) -> Self {
        self.uart1 = Some(path.into());
        self
    }

    /// Reports `id` as the USB serial adapter connected directly to the
    /// aircraft (see [`Uart::usb_device_info`]).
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

/// An open serial port. Reads return at once, so reads and writes can share
/// one lock without holding each other up for long.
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
pub struct FfsChannel {
    pub info: UsbBulkChannelInfo,
    /// Endpoint file for data to the aircraft, e.g. `/dev/usb-ffs/bulk1/ep1`.
    pub write_endpoint: PathBuf,
    /// Endpoint file for data from the aircraft, e.g. `/dev/usb-ffs/bulk1/ep2`.
    pub read_endpoint: PathBuf,
}

/// USB bulk in device mode via Linux FunctionFS, the kernel's interface for
/// USB gadget functions implemented in user space.
///
/// Setting up the USB gadget itself (configfs, mounting FunctionFS, writing
/// the descriptors) is not done here. DJI ships scripts for that with its
/// onboard computer images. Host mode is not supported; implement
/// [`UsbBulk`] yourself for it (e.g. with the `rusb` crate).
#[derive(Debug, Clone)]
pub struct LinuxUsbBulk {
    id: UsbId,
    channels: Vec<FfsChannel>,
}

impl LinuxUsbBulk {
    /// A gadget that reports itself to the aircraft as `id`.
    pub fn new(id: UsbId) -> Self {
        Self {
            id,
            channels: Vec::new(),
        }
    }

    /// Adds a channel, in PSDK's channel order (0: video streams,
    /// 1: perception images and media files, 2: other).
    ///
    /// # Panics
    ///
    /// If more channels are added than PSDK supports
    /// ([`USB_BULK_CHANNELS`]: 2 before PSDK 3.13.1, 3 after).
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
