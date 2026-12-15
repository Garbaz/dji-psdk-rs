//! The built-in OSAL and sockets, implemented in `csrc/platform.c`.
//!
//! The declarations use the bindgen types, so assigning them to the handler
//! struct fields checks them against PSDK's headers.

use core::ffi::{c_char, c_uint, c_void};

use crate::sys::{self, T_DjiReturnCode as Code};
use crate::{Result, check};

unsafe extern "C" {
    static mut dji_psdk_rs_ip_buf_size: u32;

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
    use std::sync::Barrier;
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    use std::time::{Duration, Instant};

    use super::*;
    use crate::ffi::{code, guard};

    unsafe extern "C" {
        static dji_psdk_rs_code_success: u64;
        static dji_psdk_rs_code_timeout: u64;
        static dji_psdk_rs_code_memory_alloc_failed: u64;
        static dji_psdk_rs_code_invalid_parameter: u64;
        static dji_psdk_rs_code_system_error: u64;
        fn dji_psdk_rs_test_sleeper_task(arg: *mut c_void) -> *mut c_void;
        fn dji_psdk_rs_test_call_then_sleep_task(call: *mut c_void) -> *mut c_void;
        fn dji_psdk_rs_test_polling_task(arg: *mut c_void) -> *mut c_void;
        static dji_psdk_rs_usb_bulk_info_layout: [usize; 6];
        #[cfg(psdk_3_13)]
        static dji_psdk_rs_i2c_config_layout: [usize; 3];
    }

    /// The layout of `struct dji_psdk_rs_test_call` in platform.c.
    #[repr(C)]
    struct TestCall {
        func: unsafe extern "C" fn(*mut c_void),
        arg: *mut c_void,
    }

    /// The return codes hardcoded in platform.c are PSDK's.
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

    /// The structs that platform.c spells out for the by-value parameters of
    /// UsbBulkInit and I2cInit have PSDK's layout.
    #[test]
    fn c_structs_match_bindings() {
        use core::mem::{align_of, offset_of, size_of};
        use sys::{T_DjiHalUsbBulkChannelInfo as Channel, T_DjiHalUsbBulkInfo as Usb};

        // SAFETY: plain constants defined in platform.c.
        let usb = unsafe { dji_psdk_rs_usb_bulk_info_layout };
        assert_eq!(
            usb,
            [
                size_of::<Usb>(),
                align_of::<Usb>(),
                offset_of!(Usb, pid),
                offset_of!(Usb, vid),
                offset_of!(Usb, channelInfo),
                size_of::<Channel>(),
            ]
        );
        #[cfg(psdk_3_13)]
        {
            use sys::T_DjiHalI2cConfig as I2c;
            // SAFETY: as above.
            let i2c = unsafe { dji_psdk_rs_i2c_config_layout };
            assert_eq!(
                i2c,
                [
                    size_of::<I2c>(),
                    align_of::<I2c>(),
                    offset_of!(I2c, devAddress)
                ]
            );
        }
    }

    struct Sema(sys::T_DjiSemaHandle);

    impl Sema {
        fn new(init: u32) -> Self {
            let mut h = ptr::null_mut();
            assert_eq!(
                // SAFETY: `h` is a valid out pointer.
                unsafe { dji_psdk_rs_semaphore_create(init, &mut h) },
                code::SUCCESS
            );
            Self(h)
        }
        fn timed_wait(&self, ms: u32) -> Code {
            // SAFETY: the semaphore lives until `self` is dropped.
            unsafe { dji_psdk_rs_semaphore_timed_wait(self.0, ms) }
        }
    }

    impl Drop for Sema {
        fn drop(&mut self) {
            assert_eq!(
                // SAFETY: the semaphore is not used after this.
                unsafe { dji_psdk_rs_semaphore_destroy(self.0) },
                code::SUCCESS
            );
        }
    }

    /// Timed waits in platform.c time out after the given time, and return
    /// early when posted. The arithmetic of the absolute deadline is easy to
    /// get wrong.
    #[test]
    fn semaphore_timed_wait_times_out_and_succeeds() {
        let sema = Sema::new(0);
        let start = Instant::now();
        assert_eq!(sema.timed_wait(50), code::TIMEOUT);
        assert!(start.elapsed() >= Duration::from_millis(45));

        // SAFETY: the semaphore is alive.
        assert_eq!(unsafe { dji_psdk_rs_semaphore_post(sema.0) }, code::SUCCESS);
        assert_eq!(sema.timed_wait(1000), code::SUCCESS);
        assert_eq!(
            // SAFETY: the C function rejects a null handle.
            unsafe { dji_psdk_rs_semaphore_wait(ptr::null_mut()) },
            code::INVALID_PARAMETER
        );
    }

    /// Returns the names of this process's threads.
    fn thread_names() -> Vec<String> {
        std::fs::read_dir("/proc/self/task")
            .unwrap()
            .filter_map(|e| std::fs::read_to_string(e.ok()?.path().join("comm")).ok())
            .map(|s| s.trim_end().to_owned())
            .collect()
    }

    /// Tasks run with their name cut to Linux's limit of 15 bytes, as longer
    /// names make naming fail. TaskDestroy stops a task blocked in C, which
    /// the cancellation design relies on.
    #[test]
    fn task_runs_named_and_is_cancelled_by_destroy() {
        let started = Sema::new(0);
        let mut task = ptr::null_mut();
        let name = c"psdk-test-task-with-a-long-name";
        // SAFETY: the name, the semaphore and the out pointer outlive the
        // call, and the sleeper task only posts the semaphore.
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

        // SAFETY: `task` is running and not used after this.
        assert_eq!(unsafe { dji_psdk_rs_task_destroy(task) }, code::SUCCESS);
        wait_for_exit("psdk-test-task");
    }

    /// Waits until no thread's name starts with `prefix`.
    fn wait_for_exit(prefix: &str) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while thread_names().iter().any(|n| n.starts_with(prefix)) {
            assert!(Instant::now() < deadline, "{prefix}: task still running");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// `guard` holds off PSDK's TaskDestroy, which uses `pthread_cancel`, while
    /// the Rust code runs, also through cancellation points in it. The task
    /// stops at its next cancellation point in C instead. This makes Rust
    /// code on PSDK's tasks sound: a cancel inside it would unwind through
    /// Rust frames, which is undefined behavior and in practice aborts the
    /// test process.
    #[test]
    fn cancellation_waits_for_guarded_rust_code() {
        struct Shared {
            entered: Barrier,
            cancelled: Barrier,
            finished: AtomicBool,
        }
        unsafe extern "C" fn body(arg: *mut c_void) {
            // SAFETY: `arg` is the `Shared` below, which outlives the task.
            let shared = unsafe { &*arg.cast::<Shared>() };
            guard("test", || {
                shared.entered.wait();
                // Barrier waits and sleeps are cancellation points; the
                // cancel is pending from here on.
                shared.cancelled.wait();
                std::thread::sleep(Duration::from_millis(20));
                shared.finished.store(true, SeqCst);
                Ok(())
            });
        }

        let shared = Shared {
            entered: Barrier::new(2),
            cancelled: Barrier::new(2),
            finished: AtomicBool::new(false),
        };
        let call = TestCall {
            func: body,
            arg: (&raw const shared).cast_mut().cast(),
        };
        let mut task = ptr::null_mut();
        // SAFETY: `call` and `shared` outlive the task, which the test waits
        // for to exit.
        unsafe {
            assert_eq!(
                dji_psdk_rs_task_create(
                    c"psdk-test-guard".as_ptr(),
                    Some(dji_psdk_rs_test_call_then_sleep_task),
                    0,
                    (&raw const call).cast_mut().cast(),
                    &mut task,
                ),
                code::SUCCESS
            );
        }
        shared.entered.wait();
        // SAFETY: `task` is running and not used after this.
        assert_eq!(unsafe { dji_psdk_rs_task_destroy(task) }, code::SUCCESS);
        shared.cancelled.wait();
        wait_for_exit("psdk-test-guard");
        assert!(shared.finished.load(SeqCst));
    }

    /// TaskDestroy stops a task that only calls Rust handlers, as PSDK's link
    /// task polls UartReadData. The handlers run with cancellation disabled,
    /// so without their C fronts the cancel would stay pending forever.
    #[test]
    fn destroy_stops_a_task_polling_rust_handlers() {
        crate::platform::fs::set_fronts();
        let started = Sema::new(0);
        let mut task = ptr::null_mut();
        // SAFETY: the semaphore and the out pointer outlive the call, and the
        // task only posts the semaphore and calls a front.
        unsafe {
            assert_eq!(
                dji_psdk_rs_task_create(
                    c"psdk-test-poll".as_ptr(),
                    Some(dji_psdk_rs_test_polling_task),
                    0,
                    started.0,
                    &mut task,
                ),
                code::SUCCESS
            );
        }
        assert_eq!(started.timed_wait(5000), code::SUCCESS);
        // SAFETY: `task` is running and not used after this.
        assert_eq!(unsafe { dji_psdk_rs_task_destroy(task) }, code::SUCCESS);
        wait_for_exit("psdk-test-poll");
    }

    /// Returns a free TCP or UDP port on 127.0.0.1. PSDK's Bind rejects port
    /// 0, so std picks the port.
    fn free_port(mode: sys::E_DjiSocketMode) -> u32 {
        let addr = if mode == sys::E_DjiSocketMode_DJI_SOCKET_MODE_TCP {
            std::net::TcpListener::bind("127.0.0.1:0")
                .unwrap()
                .local_addr()
        } else {
            std::net::UdpSocket::bind("127.0.0.1:0")
                .unwrap()
                .local_addr()
        };
        addr.unwrap().port().into()
    }

    fn socket(mode: sys::E_DjiSocketMode) -> sys::T_DjiSocketHandle {
        let mut h = ptr::null_mut();
        // SAFETY: `h` is a valid out pointer.
        assert_eq!(unsafe { dji_psdk_rs_socket(mode, &mut h) }, code::SUCCESS);
        h
    }

    /// The TCP functions of platform.c connect, and accept with a new handle
    /// for the connection and the peer's address in PSDK's IP string buffer.
    /// They send and receive on the connection.
    #[test]
    fn tcp_loopback() {
        let tcp = sys::E_DjiSocketMode_DJI_SOCKET_MODE_TCP;
        let (server, client) = (socket(tcp), socket(tcp));
        let (ip, port) = (c"127.0.0.1", free_port(tcp));
        let mut conn = ptr::null_mut();
        let mut peer_ip = [1 as c_char; sys::DJI_IP_ADDR_STR_SIZE_MAX as usize];
        let mut peer_port = 0u32;
        let (mut sent, mut got) = (0u32, 0u32);
        let mut buf = [0u8; 32];
        set_ip_buf_size();
        // SAFETY: the handles are open until closed at the end, and the
        // strings, buffers and out pointers are valid for each call.
        unsafe {
            assert_eq!(
                dji_psdk_rs_socket_bind(server, ip.as_ptr(), port),
                code::SUCCESS
            );
            assert_eq!(dji_psdk_rs_tcp_listen(server), code::SUCCESS);
            // Completes through the listen backlog, before the accept.
            assert_eq!(
                dji_psdk_rs_tcp_connect(client, ip.as_ptr(), port),
                code::SUCCESS
            );
            assert_eq!(
                dji_psdk_rs_tcp_accept(server, peer_ip.as_mut_ptr(), &mut peer_port, &mut conn),
                code::SUCCESS
            );
            assert_eq!(
                dji_psdk_rs_tcp_send(client, b"hello".as_ptr(), 5, &mut sent),
                code::SUCCESS
            );
            assert_eq!(
                dji_psdk_rs_tcp_recv(conn, buf.as_mut_ptr(), 32, &mut got),
                code::SUCCESS
            );
            for h in [conn, client, server] {
                assert_eq!(dji_psdk_rs_socket_close(h), code::SUCCESS);
            }
        }
        assert_eq!((sent, got), (5, 5));
        assert_eq!(&buf[..5], b"hello");
        assert_ne!(peer_port, 0);
        // SAFETY: accept wrote a NUL-terminated string to the buffer.
        let peer_ip = unsafe { core::ffi::CStr::from_ptr(peer_ip.as_ptr()) };
        assert_eq!(peer_ip, c"127.0.0.1");
    }

    /// The UDP functions of platform.c send and receive, and report the
    /// sender's address in PSDK's IP string buffer.
    #[test]
    fn udp_loopback() {
        let udp = sys::E_DjiSocketMode_DJI_SOCKET_MODE_UDP;
        let (rx, tx) = (socket(udp), socket(udp));
        let port = free_port(udp);
        let ip = c"127.0.0.1";
        let msg = b"hello psdk";
        let mut buf = [0u8; 32];
        let (mut sent, mut got, mut from_port) = (0u32, 0u32, 0u32);
        let mut from_ip = [1 as c_char; sys::DJI_IP_ADDR_STR_SIZE_MAX as usize];
        set_ip_buf_size();
        // SAFETY: the handles are open until closed at the end, and the
        // strings, buffers and out pointers are valid for each call.
        unsafe {
            assert_eq!(
                dji_psdk_rs_socket_bind(rx, ip.as_ptr(), port),
                code::SUCCESS
            );
            assert_eq!(
                dji_psdk_rs_udp_send(tx, ip.as_ptr(), port, msg.as_ptr(), 10, &mut sent),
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
        // SAFETY: recv wrote a NUL-terminated string to the buffer.
        let from_ip = unsafe { core::ffi::CStr::from_ptr(from_ip.as_ptr()) };
        assert_eq!(from_ip, c"127.0.0.1");
    }
}
