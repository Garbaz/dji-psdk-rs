//! The built-in OSAL and sockets, implemented in `csrc/platform.c`.
//!
//! The declarations use the bindgen types, so assigning them to the handler
//! struct fields checks them against PSDK's headers.

use core::ffi::{c_char, c_int, c_uint, c_void};

use crate::sys::{self, T_DjiReturnCode as Code};
use crate::{Result, check};

unsafe extern "C" {
    static mut dji_psdk_rs_ip_buf_size: u32;

    pub(super) fn dji_psdk_rs_cancel_disable() -> c_int;
    pub(super) fn dji_psdk_rs_cancel_restore(old: c_int);

    fn dji_psdk_rs_task_create(
        name: *const c_char,
        func: Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>,
        stack_size: u32,
        arg: *mut c_void,
        task: *mut sys::T_DjiTaskHandle,
    ) -> Code;
    fn dji_psdk_rs_task_destroy(task: sys::T_DjiTaskHandle) -> Code;
    fn dji_psdk_rs_task_sleep_ms(ms: u32) -> Code;
    fn dji_psdk_rs_mutex_create(mutex: *mut sys::T_DjiMutexHandle) -> Code;
    fn dji_psdk_rs_mutex_destroy(mutex: sys::T_DjiMutexHandle) -> Code;
    fn dji_psdk_rs_mutex_lock(mutex: sys::T_DjiMutexHandle) -> Code;
    fn dji_psdk_rs_mutex_unlock(mutex: sys::T_DjiMutexHandle) -> Code;
    fn dji_psdk_rs_semaphore_create(init: u32, semaphore: *mut sys::T_DjiSemaHandle) -> Code;
    fn dji_psdk_rs_semaphore_destroy(semaphore: sys::T_DjiSemaHandle) -> Code;
    fn dji_psdk_rs_semaphore_wait(semaphore: sys::T_DjiSemaHandle) -> Code;
    fn dji_psdk_rs_semaphore_timed_wait(semaphore: sys::T_DjiSemaHandle, wait_ms: u32) -> Code;
    fn dji_psdk_rs_semaphore_post(semaphore: sys::T_DjiSemaHandle) -> Code;
    fn dji_psdk_rs_get_time_ms(ms: *mut u32) -> Code;
    fn dji_psdk_rs_get_time_us(us: *mut u64) -> Code;
    fn dji_psdk_rs_get_random_num(num: *mut u16) -> Code;
    fn dji_psdk_rs_malloc(size: u32) -> *mut c_void;
    fn dji_psdk_rs_free(ptr: *mut c_void);

    fn dji_psdk_rs_socket(mode: sys::E_DjiSocketMode, handle: *mut sys::T_DjiSocketHandle) -> Code;
    fn dji_psdk_rs_socket_close(handle: sys::T_DjiSocketHandle) -> Code;
    fn dji_psdk_rs_socket_bind(
        handle: sys::T_DjiSocketHandle,
        ip: *const c_char,
        port: u32,
    ) -> Code;
    fn dji_psdk_rs_udp_send(
        handle: sys::T_DjiSocketHandle,
        ip: *const c_char,
        port: u32,
        buf: *const u8,
        len: u32,
        real_len: *mut u32,
    ) -> Code;
    fn dji_psdk_rs_udp_recv(
        handle: sys::T_DjiSocketHandle,
        ip: *mut c_char,
        port: *mut u32,
        buf: *mut u8,
        len: u32,
        real_len: *mut u32,
    ) -> Code;
    fn dji_psdk_rs_tcp_listen(handle: sys::T_DjiSocketHandle) -> Code;
    fn dji_psdk_rs_tcp_accept(
        handle: sys::T_DjiSocketHandle,
        ip: *mut c_char,
        port: *mut u32,
        out: *mut sys::T_DjiSocketHandle,
    ) -> Code;
    fn dji_psdk_rs_tcp_connect(
        handle: sys::T_DjiSocketHandle,
        ip: *const c_char,
        port: u32,
    ) -> Code;
    fn dji_psdk_rs_tcp_send(
        handle: sys::T_DjiSocketHandle,
        buf: *const u8,
        len: u32,
        real_len: *mut u32,
    ) -> Code;
    fn dji_psdk_rs_tcp_recv(
        handle: sys::T_DjiSocketHandle,
        buf: *mut u8,
        len: u32,
        real_len: *mut u32,
    ) -> Code;
}

fn osal_handler() -> sys::T_DjiOsalHandler {
    sys::T_DjiOsalHandler {
        TaskCreate: Some(dji_psdk_rs_task_create),
        TaskDestroy: Some(dji_psdk_rs_task_destroy),
        TaskSleepMs: Some(dji_psdk_rs_task_sleep_ms),
        MutexCreate: Some(dji_psdk_rs_mutex_create),
        MutexDestroy: Some(dji_psdk_rs_mutex_destroy),
        MutexLock: Some(dji_psdk_rs_mutex_lock),
        MutexUnlock: Some(dji_psdk_rs_mutex_unlock),
        SemaphoreCreate: Some(dji_psdk_rs_semaphore_create),
        SemaphoreDestroy: Some(dji_psdk_rs_semaphore_destroy),
        SemaphoreWait: Some(dji_psdk_rs_semaphore_wait),
        SemaphoreTimedWait: Some(dji_psdk_rs_semaphore_timed_wait),
        SemaphorePost: Some(dji_psdk_rs_semaphore_post),
        GetTimeMs: Some(dji_psdk_rs_get_time_ms),
        GetTimeUs: Some(dji_psdk_rs_get_time_us),
        GetRandomNum: Some(dji_psdk_rs_get_random_num),
        Malloc: Some(dji_psdk_rs_malloc),
        Free: Some(dji_psdk_rs_free),
    }
}

fn socket_handler() -> sys::T_DjiSocketHandler {
    sys::T_DjiSocketHandler {
        Socket: Some(dji_psdk_rs_socket),
        Close: Some(dji_psdk_rs_socket_close),
        Bind: Some(dji_psdk_rs_socket_bind),
        UdpSendData: Some(dji_psdk_rs_udp_send),
        UdpRecvData: Some(dji_psdk_rs_udp_recv),
        TcpListen: Some(dji_psdk_rs_tcp_listen),
        TcpAccept: Some(dji_psdk_rs_tcp_accept),
        TcpConnect: Some(dji_psdk_rs_tcp_connect),
        TcpSendData: Some(dji_psdk_rs_tcp_send),
        TcpRecvData: Some(dji_psdk_rs_tcp_recv),
    }
}

pub(super) fn install_osal() -> Result<()> {
    // SAFETY: PSDK copies the table; the functions stay valid forever.
    check(unsafe { sys::DjiPlatform_RegOsalHandler(&osal_handler()) })
}

pub(super) fn install_sockets() -> Result<()> {
    set_ip_buf_size();
    // SAFETY: as above.
    check(unsafe { sys::DjiPlatform_RegSocketHandler(&socket_handler()) })
}

fn set_ip_buf_size() {
    // SAFETY: written before the socket functions are registered, so no
    // other thread reads it yet; later writes store the same value.
    unsafe { dji_psdk_rs_ip_buf_size = sys::DJI_IP_ADDR_STR_SIZE_MAX };
}

// `E_DjiSocketMode` is a plain C enum; the C side hardcodes its values.
const _: () = {
    assert!(sys::E_DjiSocketMode_DJI_SOCKET_MODE_UDP as c_uint == 0);
    assert!(sys::E_DjiSocketMode_DJI_SOCKET_MODE_TCP as c_uint == 1);
};

#[cfg(test)]
mod tests {
    //! These call the C functions directly, without registering them.

    use core::ptr;
    use std::time::{Duration, Instant};

    use super::*;
    use crate::platform::code;

    unsafe extern "C" {
        static dji_psdk_rs_code_success: u64;
        static dji_psdk_rs_code_timeout: u64;
        static dji_psdk_rs_code_memory_alloc_failed: u64;
        static dji_psdk_rs_code_invalid_parameter: u64;
        static dji_psdk_rs_code_system_error: u64;
        fn dji_psdk_rs_test_sleeper_task(arg: *mut c_void) -> *mut c_void;
    }

    #[test]
    fn c_error_codes_match_bindings() {
        // SAFETY: plain constants defined in platform.c.
        unsafe {
            assert_eq!(dji_psdk_rs_code_success, code::SUCCESS);
            assert_eq!(dji_psdk_rs_code_timeout, code::TIMEOUT);
            assert_eq!(
                dji_psdk_rs_code_memory_alloc_failed,
                code::MEMORY_ALLOC_FAILED
            );
            assert_eq!(dji_psdk_rs_code_invalid_parameter, code::INVALID_PARAMETER);
            assert_eq!(dji_psdk_rs_code_system_error, code::SYSTEM_ERROR);
        }
    }

    struct Sema(sys::T_DjiSemaHandle);

    impl Sema {
        fn new(init: u32) -> Self {
            let mut h = ptr::null_mut();
            assert_eq!(
                unsafe { dji_psdk_rs_semaphore_create(init, &mut h) },
                code::SUCCESS
            );
            Self(h)
        }
        fn timed_wait(&self, ms: u32) -> Code {
            unsafe { dji_psdk_rs_semaphore_timed_wait(self.0, ms) }
        }
    }

    impl Drop for Sema {
        fn drop(&mut self) {
            assert_eq!(
                unsafe { dji_psdk_rs_semaphore_destroy(self.0) },
                code::SUCCESS
            );
        }
    }

    #[test]
    fn semaphore_timed_wait_times_out_and_succeeds() {
        let sema = Sema::new(0);
        let start = Instant::now();
        assert_eq!(sema.timed_wait(50), code::TIMEOUT);
        assert!(start.elapsed() >= Duration::from_millis(45));

        assert_eq!(unsafe { dji_psdk_rs_semaphore_post(sema.0) }, code::SUCCESS);
        assert_eq!(sema.timed_wait(1000), code::SUCCESS);
        assert_eq!(
            unsafe { dji_psdk_rs_semaphore_wait(ptr::null_mut()) },
            code::INVALID_PARAMETER
        );
    }

    #[test]
    fn mutex_lock_unlock() {
        let mut m = ptr::null_mut();
        unsafe {
            assert_eq!(dji_psdk_rs_mutex_create(&mut m), code::SUCCESS);
            assert_eq!(dji_psdk_rs_mutex_lock(m), code::SUCCESS);
            assert_eq!(dji_psdk_rs_mutex_unlock(m), code::SUCCESS);
            assert_eq!(dji_psdk_rs_mutex_destroy(m), code::SUCCESS);
        }
    }

    #[test]
    fn time_is_monotonic_and_sleep_sleeps() {
        let (mut ms0, mut us0, mut us1) = (0u32, 0u64, 0u64);
        unsafe {
            assert_eq!(dji_psdk_rs_get_time_ms(&mut ms0), code::SUCCESS);
            assert_eq!(dji_psdk_rs_get_time_us(&mut us0), code::SUCCESS);
            assert_eq!(dji_psdk_rs_task_sleep_ms(20), code::SUCCESS);
            assert_eq!(dji_psdk_rs_get_time_us(&mut us1), code::SUCCESS);
        }
        assert!(us1 - us0 >= 20_000, "{us0} -> {us1}");
    }

    #[test]
    fn malloc_free_and_random() {
        unsafe {
            let p = dji_psdk_rs_malloc(64);
            assert!(!p.is_null());
            dji_psdk_rs_free(p);
            let mut n = 0u16;
            assert_eq!(dji_psdk_rs_get_random_num(&mut n), code::SUCCESS);
        }
    }

    /// Names of this process's threads.
    fn thread_names() -> Vec<String> {
        std::fs::read_dir("/proc/self/task")
            .unwrap()
            .filter_map(|e| std::fs::read_to_string(e.ok()?.path().join("comm")).ok())
            .map(|s| s.trim_end().to_owned())
            .collect()
    }

    #[test]
    fn task_runs_named_and_is_cancelled_by_destroy() {
        let started = Sema::new(0);
        let mut task = ptr::null_mut();
        let name = c"psdk-test-task-with-a-long-name";
        unsafe {
            assert_eq!(
                dji_psdk_rs_task_create(
                    name.as_ptr(),
                    Some(dji_psdk_rs_test_sleeper_task),
                    2048,
                    started.0,
                    &mut task,
                ),
                code::SUCCESS
            );
        }
        assert_eq!(started.timed_wait(5000), code::SUCCESS);
        // Truncated to Linux's 15-byte limit.
        assert!(thread_names().iter().any(|n| n == "psdk-test-task-"));

        assert_eq!(unsafe { dji_psdk_rs_task_destroy(task) }, code::SUCCESS);
        let deadline = Instant::now() + Duration::from_secs(5);
        while thread_names()
            .iter()
            .any(|n| n.starts_with("psdk-test-task"))
        {
            assert!(
                Instant::now() < deadline,
                "task still running after TaskDestroy"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn udp_loopback() {
        let (mut rx, mut tx) = (ptr::null_mut(), ptr::null_mut());
        let mode = sys::E_DjiSocketMode_DJI_SOCKET_MODE_UDP;
        unsafe {
            assert_eq!(dji_psdk_rs_socket(mode, &mut rx), code::SUCCESS);
            assert_eq!(dji_psdk_rs_socket(mode, &mut tx), code::SUCCESS);
        }
        // PSDK's Bind rejects port 0, so pick a free port via std first.
        let port = std::net::UdpSocket::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let ip = c"127.0.0.1";
        let msg = b"hello psdk";
        let mut buf = [0u8; 32];
        let (mut sent, mut got, mut from_port) = (0u32, 0u32, 0u32);
        let mut from_ip = [1 as c_char; sys::DJI_IP_ADDR_STR_SIZE_MAX as usize];
        set_ip_buf_size();
        unsafe {
            assert_eq!(
                dji_psdk_rs_socket_bind(rx, ip.as_ptr(), port.into()),
                code::SUCCESS
            );
            assert_eq!(
                dji_psdk_rs_udp_send(tx, ip.as_ptr(), port.into(), msg.as_ptr(), 10, &mut sent),
                code::SUCCESS
            );
            assert_eq!(
                dji_psdk_rs_udp_recv(
                    rx,
                    from_ip.as_mut_ptr(),
                    &mut from_port,
                    buf.as_mut_ptr(),
                    32,
                    &mut got
                ),
                code::SUCCESS
            );
            assert_eq!(dji_psdk_rs_socket_close(rx), code::SUCCESS);
            assert_eq!(dji_psdk_rs_socket_close(tx), code::SUCCESS);
        }
        assert_eq!((sent, got), (10, 10));
        assert_eq!(&buf[..10], msg);
        assert_ne!(from_port, 0);
        let from_ip = unsafe { core::ffi::CStr::from_ptr(from_ip.as_ptr()) };
        assert_eq!(from_ip, c"127.0.0.1");
    }
}
