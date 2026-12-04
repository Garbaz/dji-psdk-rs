//! Registers a platform with the real libpayloadsdk. Kept in its own test
//! binary because registration is process-wide and works once.

use std::io;

use dji_psdk::platform::{Channel, Platform, Uart, UartNum};
use dji_psdk::sys;

struct NoUart;

struct NoPort;

impl Channel for NoPort {
    fn read(&self, _: &mut [u8]) -> io::Result<usize> {
        Ok(0)
    }
    fn write(&self, buf: &[u8]) -> io::Result<usize> {
        Ok(buf.len())
    }
}

impl Uart for NoUart {
    type Port = NoPort;
    fn open(&self, _: UartNum, _: u32) -> io::Result<NoPort> {
        Ok(NoPort)
    }
}

#[test]
fn install_registers_handlers_once() {
    assert!(unsafe { sys::DjiPlatform_GetOsalHandler() }.is_null());
    assert!(unsafe { sys::DjiPlatform_GetFileSystemHandler() }.is_null());

    Platform::new(NoUart).install().unwrap();

    // PSDK now hands out our OSAL; use it the way PSDK would.
    let osal = unsafe { &*sys::DjiPlatform_GetOsalHandler() };
    let (mut t0, mut t1) = (0u64, 0u64);
    unsafe {
        assert_eq!(osal.GetTimeUs.unwrap()(&mut t0), 0);
        assert_eq!(osal.TaskSleepMs.unwrap()(5), 0);
        assert_eq!(osal.GetTimeUs.unwrap()(&mut t1), 0);
    }
    assert!(t1 - t0 >= 5_000);
    assert!(!unsafe { sys::DjiPlatform_GetFileSystemHandler() }.is_null());
    // No network was added, so no sockets either.
    assert!(unsafe { sys::DjiPlatform_GetSocketHandler() }.is_null());

    let err = Platform::new(NoUart).install().unwrap_err();
    assert!(err.is(sys::DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_BUSY));
}
