/*
 * Built-in OSAL and socket handlers for the DJI Payload SDK on Linux, and
 * the C fronts of the Rust hardware and file system handlers.
 *
 * These functions are registered with PSDK directly (no Rust in between)
 * because PSDK destroys its tasks with pthread_cancel. Cancellation unwinds
 * the target thread's stack, and unwinding through Rust frames that way is
 * undefined behaviour. So the calls where a PSDK task can be cancelled
 * (sleeping, waiting on a semaphore, blocking socket I/O, and the start of
 * each call to a Rust handler) must have only C frames on the stack. See
 * src/platform/mod.rs for the full rationale.
 *
 * This file is our own code. It does not include DJI's headers (they are
 * not always available, e.g. with the `download` feature), so the signatures
 * are spelled out with plain C types. The Rust side declares the same
 * functions with the bindgen types, which checks that they match.
 */

#define _GNU_SOURCE
#include <arpa/inet.h>
#include <errno.h>
#include <netinet/in.h>
#include <pthread.h>
#include <semaphore.h>
#include <stdatomic.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <time.h>
#include <unistd.h>

typedef uint64_t ret_t;

/* DjiErrorCode values; a Rust test checks them against the bindings. */
#define CODE_SUCCESS 0
#define CODE_TIMEOUT 225
#define CODE_MEMORY_ALLOC_FAILED 226
#define CODE_INVALID_PARAMETER 227
#define CODE_SYSTEM_ERROR 236

const uint64_t dji_psdk_rs_code_success = CODE_SUCCESS;
const uint64_t dji_psdk_rs_code_timeout = CODE_TIMEOUT;
const uint64_t dji_psdk_rs_code_memory_alloc_failed = CODE_MEMORY_ALLOC_FAILED;
const uint64_t dji_psdk_rs_code_invalid_parameter = CODE_INVALID_PARAMETER;
const uint64_t dji_psdk_rs_code_system_error = CODE_SYSTEM_ERROR;

/* E_DjiSocketMode */
#define SOCKET_MODE_UDP 0
#define SOCKET_MODE_TCP 1

/* Receive buffer for UDP sockets, large enough for video streams. The kernel
 * caps it at net.core.rmem_max, which is left to the system to configure. */
#define UDP_RCVBUF_SIZE (10 * 1000 * 1000)

/* ---- Cancellation control for the Rust side --------------------------- */

/* Rust code runs with cancellation disabled so that a pending cancel can
 * only take effect in C. Returns the previous state for _restore. */
int dji_psdk_rs_cancel_disable(void)
{
    int old = PTHREAD_CANCEL_ENABLE;
    pthread_setcancelstate(PTHREAD_CANCEL_DISABLE, &old);
    return old;
}

void dji_psdk_rs_cancel_restore(int old)
{
    int ignored;
    pthread_setcancelstate(old, &ignored);
}

/* ---- Fronts of the Rust handlers --------------------------------------- */

/* PSDK calls the hardware and file system handlers on its tasks, and stops
 * those tasks with TaskDestroy. The Rust handlers run with cancellation
 * disabled, so a task that only calls them, such as PSDK's link task
 * polling UartReadData, would never reach a cancellation point and never
 * stop. In DJI's sample handlers, the system calls (read(), write(), ...)
 * are those cancellation points. Here each Rust handler has a C front that
 * PSDK calls instead: it acts on a pending cancel, then calls the Rust
 * function, which only has C frames below it.
 *
 * The Rust functions are generic over the user's implementation, so Rust
 * passes them in through the setters before it registers the fronts. They
 * are atomic, as a test can set them while another test's PSDK threads use
 * them. */

/* The by-value parameters of UsbBulkInit and I2cInit, as in dji_platform.h.
 * A Rust test checks their layout against the bindings. */
struct usb_bulk_channel_info {
    uint16_t interface_num;
    uint16_t end_point_in;
    uint16_t end_point_out;
};

struct usb_bulk_info {
    bool is_usb_host;
    uint16_t pid;
    uint16_t vid;
    struct usb_bulk_channel_info channel_info;
};

struct i2c_config {
    uint32_t i2c_speed;
    uint16_t dev_address;
};

const size_t dji_psdk_rs_usb_bulk_info_layout[] = {
    sizeof(struct usb_bulk_info),
    _Alignof(struct usb_bulk_info),
    offsetof(struct usb_bulk_info, pid),
    offsetof(struct usb_bulk_info, vid),
    offsetof(struct usb_bulk_info, channel_info),
    sizeof(struct usb_bulk_channel_info),
};
const size_t dji_psdk_rs_i2c_config_layout[] = {
    sizeof(struct i2c_config),
    _Alignof(struct i2c_config),
    offsetof(struct i2c_config, dev_address),
};

/* Defines the front dji_psdk_rs_NAME and its setter dji_psdk_rs_set_NAME.
 * PARAMS is the parameter list, ARGS the same names as an argument list. */
#define FRONT(name, params, args)                                       \
    static ret_t (*_Atomic name##_rust) params;                         \
    void dji_psdk_rs_set_##name(ret_t (*rust) params)                   \
    {                                                                   \
        atomic_store_explicit(&name##_rust, rust, memory_order_relaxed); \
    }                                                                   \
    ret_t dji_psdk_rs_##name params                                     \
    {                                                                   \
        pthread_testcancel();                                           \
        return atomic_load_explicit(&name##_rust, memory_order_relaxed) args; \
    }

FRONT(uart_init, (unsigned int num, uint32_t baud_rate, void **handle), (num, baud_rate, handle))
FRONT(uart_deinit, (void *handle), (handle))
FRONT(uart_write, (void *handle, const uint8_t *buf, uint32_t len, uint32_t *real_len),
      (handle, buf, len, real_len))
FRONT(uart_read, (void *handle, uint8_t *buf, uint32_t len, uint32_t *real_len),
      (handle, buf, len, real_len))
FRONT(uart_status, (unsigned int num, void *status), (num, status))
FRONT(uart_device_info, (void *info), (info))

FRONT(usb_bulk_init, (struct usb_bulk_info info, void **handle), (info, handle))
FRONT(usb_bulk_deinit, (void *handle), (handle))
FRONT(usb_bulk_write, (void *handle, const uint8_t *buf, uint32_t len, uint32_t *real_len),
      (handle, buf, len, real_len))
FRONT(usb_bulk_read, (void *handle, uint8_t *buf, uint32_t len, uint32_t *real_len),
      (handle, buf, len, real_len))
FRONT(usb_bulk_device_info, (void *info), (info))

FRONT(network_init, (const char *ip, const char *netmask, void **handle), (ip, netmask, handle))
FRONT(network_deinit, (void *handle), (handle))
FRONT(network_device_info, (void *info), (info))

FRONT(i2c_init, (struct i2c_config config, void **handle), (config, handle))
FRONT(i2c_deinit, (void *handle), (handle))
FRONT(i2c_write,
      (void *handle, uint16_t address, const uint8_t *buf, uint32_t len, uint32_t *real_len),
      (handle, address, buf, len, real_len))
FRONT(i2c_read, (void *handle, uint16_t address, uint8_t *buf, uint32_t len, uint32_t *real_len),
      (handle, address, buf, len, real_len))

FRONT(file_open, (const char *name, const char *mode, void **handle), (name, mode, handle))
FRONT(file_close, (void *handle), (handle))
FRONT(file_write, (void *handle, const uint8_t *buf, uint32_t len, uint32_t *real_len),
      (handle, buf, len, real_len))
FRONT(file_read, (void *handle, uint8_t *buf, uint32_t len, uint32_t *real_len),
      (handle, buf, len, real_len))
FRONT(file_seek, (void *handle, uint32_t offset), (handle, offset))
FRONT(file_sync, (void *handle), (handle))
FRONT(dir_open, (const char *dir, void **handle), (dir, handle))
FRONT(dir_close, (void *handle), (handle))
FRONT(dir_read, (void *handle, void *info), (handle, info))
FRONT(mkdir, (const char *dir), (dir))
FRONT(unlink, (const char *target), (target))
FRONT(rename, (const char *from, const char *to), (from, to))
FRONT(stat, (const char *target, void *info), (target, info))

/* ---- Tasks ------------------------------------------------------------- */

ret_t dji_psdk_rs_task_create(const char *name, void *(*func)(void *), uint32_t stack_size, void *arg,
                              void **task)
{
    pthread_t *thread;
    char short_name[16];

    /* PSDK's stack sizes are tuned for RTOS targets (a few KiB) and too small
     * for Linux threads, so the default stack size is used. */
    (void) stack_size;

    if (func == NULL || task == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    thread = malloc(sizeof(*thread));
    if (thread == NULL) {
        return CODE_MEMORY_ALLOC_FAILED;
    }
    /* New threads start with deferred cancellation (the pthread default). */
    if (pthread_create(thread, NULL, func, arg) != 0) {
        free(thread);
        return CODE_SYSTEM_ERROR;
    }
    if (name != NULL) {
        /* Linux limits thread names to 15 bytes; naming is best effort. */
        strncpy(short_name, name, sizeof(short_name) - 1);
        short_name[sizeof(short_name) - 1] = '\0';
        pthread_setname_np(*thread, short_name);
    }
    *task = thread;
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_task_destroy(void *task)
{
    pthread_t thread;

    if (task == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    thread = *(pthread_t *) task;
    free(task);
    /* The thread stops at its next cancellation point; detaching lets the
     * system reclaim it then. Neither call blocks, also when a task destroys
     * itself. */
    pthread_cancel(thread);
    pthread_detach(thread);
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_task_sleep_ms(uint32_t ms)
{
    struct timespec remaining = {
        .tv_sec = ms / 1000,
        .tv_nsec = (long) (ms % 1000) * 1000000L,
    };

    while (nanosleep(&remaining, &remaining) != 0 && errno == EINTR) {
    }
    return CODE_SUCCESS;
}

/* ---- Mutexes ----------------------------------------------------------- */

ret_t dji_psdk_rs_mutex_create(void **mutex)
{
    pthread_mutex_t *m;

    if (mutex == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    m = malloc(sizeof(*m));
    if (m == NULL) {
        return CODE_MEMORY_ALLOC_FAILED;
    }
    if (pthread_mutex_init(m, NULL) != 0) {
        free(m);
        return CODE_SYSTEM_ERROR;
    }
    *mutex = m;
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_mutex_destroy(void *mutex)
{
    if (mutex == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    if (pthread_mutex_destroy(mutex) != 0) {
        return CODE_SYSTEM_ERROR;
    }
    free(mutex);
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_mutex_lock(void *mutex)
{
    if (mutex == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    return pthread_mutex_lock(mutex) == 0 ? CODE_SUCCESS : CODE_SYSTEM_ERROR;
}

ret_t dji_psdk_rs_mutex_unlock(void *mutex)
{
    if (mutex == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    return pthread_mutex_unlock(mutex) == 0 ? CODE_SUCCESS : CODE_SYSTEM_ERROR;
}

/* ---- Semaphores -------------------------------------------------------- */

ret_t dji_psdk_rs_semaphore_create(uint32_t init_value, void **semaphore)
{
    sem_t *s;

    if (semaphore == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    s = malloc(sizeof(*s));
    if (s == NULL) {
        return CODE_MEMORY_ALLOC_FAILED;
    }
    if (sem_init(s, 0, init_value) != 0) {
        free(s);
        return CODE_SYSTEM_ERROR;
    }
    *semaphore = s;
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_semaphore_destroy(void *semaphore)
{
    if (semaphore == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    if (sem_destroy(semaphore) != 0) {
        return CODE_SYSTEM_ERROR;
    }
    free(semaphore);
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_semaphore_wait(void *semaphore)
{
    if (semaphore == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    while (sem_wait(semaphore) != 0) {
        if (errno != EINTR) {
            return CODE_SYSTEM_ERROR;
        }
    }
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_semaphore_timed_wait(void *semaphore, uint32_t wait_ms)
{
    struct timespec deadline;

    if (semaphore == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    /* sem_timedwait only takes CLOCK_REALTIME deadlines. sem_clockwait would
     * allow CLOCK_MONOTONIC but needs glibc 2.30, newer than some onboard
     * computers ship (e.g. Ubuntu 18.04 on Manifold 2 / Jetson). */
    clock_gettime(CLOCK_REALTIME, &deadline);
    deadline.tv_sec += wait_ms / 1000;
    deadline.tv_nsec += (long) (wait_ms % 1000) * 1000000L;
    if (deadline.tv_nsec >= 1000000000L) {
        deadline.tv_sec += 1;
        deadline.tv_nsec -= 1000000000L;
    }
    while (sem_timedwait(semaphore, &deadline) != 0) {
        if (errno == ETIMEDOUT) {
            return CODE_TIMEOUT;
        }
        if (errno != EINTR) {
            return CODE_SYSTEM_ERROR;
        }
    }
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_semaphore_post(void *semaphore)
{
    if (semaphore == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    return sem_post(semaphore) == 0 ? CODE_SUCCESS : CODE_SYSTEM_ERROR;
}

/* ---- Time, random numbers, memory -------------------------------------- */

static pthread_once_t s_init_once = PTHREAD_ONCE_INIT;
static uint64_t s_epoch_us;

static uint64_t monotonic_us(void)
{
    struct timespec now;

    clock_gettime(CLOCK_MONOTONIC, &now);
    return (uint64_t) now.tv_sec * 1000000u + (uint64_t) now.tv_nsec / 1000u;
}

static void init_once(void)
{
    s_epoch_us = monotonic_us();
    srandom((unsigned) time(NULL) ^ (unsigned) getpid());
}

/* Both clocks count from the first time-related call, so the 32-bit
 * millisecond clock wraps 49 days after start rather than after boot. They
 * use CLOCK_MONOTONIC so they never jump when the wall clock is set. */
ret_t dji_psdk_rs_get_time_ms(uint32_t *ms)
{
    if (ms == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    pthread_once(&s_init_once, init_once);
    *ms = (uint32_t) ((monotonic_us() - s_epoch_us) / 1000u);
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_get_time_us(uint64_t *us)
{
    if (us == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    pthread_once(&s_init_once, init_once);
    *us = monotonic_us() - s_epoch_us;
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_get_random_num(uint16_t *num)
{
    if (num == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    pthread_once(&s_init_once, init_once);
    *num = (uint16_t) random();
    return CODE_SUCCESS;
}

void *dji_psdk_rs_malloc(uint32_t size)
{
    return malloc(size);
}

void dji_psdk_rs_free(void *ptr)
{
    free(ptr);
}

/* ---- Sockets (IPv4) ---------------------------------------------------- */

struct socket_handle {
    int fd;
};

/* Size of the `ip` buffers PSDK passes (DJI_IP_ADDR_STR_SIZE_MAX, which
 * differs between PSDK versions). Set from Rust before registration. */
uint32_t dji_psdk_rs_ip_buf_size = 0;

/* Writes the address of `addr` to `ip` if it fits, else an empty string. */
static void write_ip(char *ip, const struct sockaddr_in *addr)
{
    char text[INET_ADDRSTRLEN];

    if (ip == NULL || dji_psdk_rs_ip_buf_size == 0) {
        return;
    }
    if (inet_ntop(AF_INET, &addr->sin_addr, text, sizeof(text)) == NULL ||
        strlen(text) >= dji_psdk_rs_ip_buf_size) {
        text[0] = '\0';
    }
    memcpy(ip, text, strlen(text) + 1);
}

static int to_sockaddr(const char *ip, uint32_t port, struct sockaddr_in *addr)
{
    if (ip == NULL || port == 0 || port > UINT16_MAX) {
        return -1;
    }
    memset(addr, 0, sizeof(*addr));
    addr->sin_family = AF_INET;
    addr->sin_port = htons((uint16_t) port);
    return inet_pton(AF_INET, ip, &addr->sin_addr) == 1 ? 0 : -1;
}

ret_t dji_psdk_rs_socket(unsigned int mode, void **socket_handle)
{
    struct socket_handle *h;
    int fd;
    int one = 1;
    int rcvbuf = UDP_RCVBUF_SIZE;

    if (socket_handle == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    if (mode == SOCKET_MODE_UDP) {
        fd = socket(AF_INET, SOCK_DGRAM | SOCK_CLOEXEC, 0);
        if (fd >= 0 && (setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &one, sizeof(one)) != 0 ||
                        setsockopt(fd, SOL_SOCKET, SO_RCVBUF, &rcvbuf, sizeof(rcvbuf)) != 0)) {
            close(fd);
            return CODE_SYSTEM_ERROR;
        }
    } else if (mode == SOCKET_MODE_TCP) {
        fd = socket(AF_INET, SOCK_STREAM | SOCK_CLOEXEC, 0);
    } else {
        return CODE_INVALID_PARAMETER;
    }
    if (fd < 0) {
        return CODE_SYSTEM_ERROR;
    }
    h = malloc(sizeof(*h));
    if (h == NULL) {
        close(fd);
        return CODE_MEMORY_ALLOC_FAILED;
    }
    h->fd = fd;
    *socket_handle = h;
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_socket_close(void *socket_handle)
{
    struct socket_handle *h = socket_handle;
    int ret;

    if (h == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    ret = close(h->fd);
    free(h);
    return ret == 0 ? CODE_SUCCESS : CODE_SYSTEM_ERROR;
}

ret_t dji_psdk_rs_socket_bind(void *socket_handle, const char *ip, uint32_t port)
{
    struct socket_handle *h = socket_handle;
    struct sockaddr_in addr;

    if (h == NULL || to_sockaddr(ip, port, &addr) != 0) {
        return CODE_INVALID_PARAMETER;
    }
    return bind(h->fd, (struct sockaddr *) &addr, sizeof(addr)) == 0 ? CODE_SUCCESS : CODE_SYSTEM_ERROR;
}

ret_t dji_psdk_rs_udp_send(void *socket_handle, const char *ip, uint32_t port, const uint8_t *buf, uint32_t len,
                           uint32_t *real_len)
{
    struct socket_handle *h = socket_handle;
    struct sockaddr_in addr;
    ssize_t n;

    if (h == NULL || buf == NULL || len == 0 || real_len == NULL || to_sockaddr(ip, port, &addr) != 0) {
        return CODE_INVALID_PARAMETER;
    }
    do {
        n = sendto(h->fd, buf, len, MSG_NOSIGNAL, (struct sockaddr *) &addr, sizeof(addr));
    } while (n < 0 && errno == EINTR);
    if (n < 0) {
        return CODE_SYSTEM_ERROR;
    }
    *real_len = (uint32_t) n;
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_udp_recv(void *socket_handle, char *ip, uint32_t *port, uint8_t *buf, uint32_t len,
                           uint32_t *real_len)
{
    struct socket_handle *h = socket_handle;
    struct sockaddr_in addr;
    socklen_t addr_len;
    ssize_t n;

    if (h == NULL || buf == NULL || len == 0 || real_len == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    do {
        addr_len = sizeof(addr);
        n = recvfrom(h->fd, buf, len, 0, (struct sockaddr *) &addr, &addr_len);
    } while (n < 0 && errno == EINTR);
    if (n < 0) {
        return CODE_SYSTEM_ERROR;
    }
    write_ip(ip, &addr);
    if (port != NULL) {
        *port = ntohs(addr.sin_port);
    }
    *real_len = (uint32_t) n;
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_tcp_listen(void *socket_handle)
{
    struct socket_handle *h = socket_handle;

    if (h == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    return listen(h->fd, 5) == 0 ? CODE_SUCCESS : CODE_SYSTEM_ERROR;
}

ret_t dji_psdk_rs_tcp_accept(void *socket_handle, char *ip, uint32_t *port, void **out_socket_handle)
{
    struct socket_handle *h = socket_handle;
    struct socket_handle *out;
    struct sockaddr_in addr;
    socklen_t addr_len;
    int fd;

    if (h == NULL || out_socket_handle == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    do {
        addr_len = sizeof(addr);
        fd = accept4(h->fd, (struct sockaddr *) &addr, &addr_len, SOCK_CLOEXEC);
    } while (fd < 0 && errno == EINTR);
    if (fd < 0) {
        return CODE_SYSTEM_ERROR;
    }
    out = malloc(sizeof(*out));
    if (out == NULL) {
        close(fd);
        return CODE_MEMORY_ALLOC_FAILED;
    }
    out->fd = fd;
    write_ip(ip, &addr);
    if (port != NULL) {
        *port = ntohs(addr.sin_port);
    }
    *out_socket_handle = out;
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_tcp_connect(void *socket_handle, const char *ip, uint32_t port)
{
    struct socket_handle *h = socket_handle;
    struct sockaddr_in addr;

    if (h == NULL || to_sockaddr(ip, port, &addr) != 0) {
        return CODE_INVALID_PARAMETER;
    }
    /* An interrupted connect continues in the background and cannot be
     * restarted, so EINTR is reported as an error. */
    return connect(h->fd, (struct sockaddr *) &addr, sizeof(addr)) == 0 ? CODE_SUCCESS : CODE_SYSTEM_ERROR;
}

ret_t dji_psdk_rs_tcp_send(void *socket_handle, const uint8_t *buf, uint32_t len, uint32_t *real_len)
{
    struct socket_handle *h = socket_handle;
    ssize_t n;

    if (h == NULL || buf == NULL || len == 0 || real_len == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    do {
        n = send(h->fd, buf, len, MSG_NOSIGNAL);
    } while (n < 0 && errno == EINTR);
    if (n < 0) {
        return CODE_SYSTEM_ERROR;
    }
    *real_len = (uint32_t) n;
    return CODE_SUCCESS;
}

ret_t dji_psdk_rs_tcp_recv(void *socket_handle, uint8_t *buf, uint32_t len, uint32_t *real_len)
{
    struct socket_handle *h = socket_handle;
    ssize_t n;

    if (h == NULL || buf == NULL || len == 0 || real_len == NULL) {
        return CODE_INVALID_PARAMETER;
    }
    do {
        n = recv(h->fd, buf, len, 0);
    } while (n < 0 && errno == EINTR);
    if (n < 0) {
        return CODE_SYSTEM_ERROR;
    }
    *real_len = (uint32_t) n;
    return CODE_SUCCESS;
}

/* ---- Test support ------------------------------------------------------ */

/* A task body with only C frames, so tests can cancel it soundly.
 * Signals `arg` (a sem_t) once running, then sleeps until cancelled. */
void *dji_psdk_rs_test_sleeper_task(void *arg)
{
    sem_post(arg);
    for (;;) {
        dji_psdk_rs_task_sleep_ms(10);
    }
    return NULL;
}

struct dji_psdk_rs_test_call {
    void (*func)(void *);
    void *arg;
};

/* A task body that calls `call->func(call->arg)` (Rust code), then sleeps in
 * C until cancelled, so tests can cancel it while the Rust code runs. */
void *dji_psdk_rs_test_call_then_sleep_task(void *call)
{
    const struct dji_psdk_rs_test_call *c = call;
    c->func(c->arg);
    for (;;) {
        dji_psdk_rs_task_sleep_ms(10);
    }
    return NULL;
}

/* A task body that calls a Rust handler in a loop, with no cancellation
 * point of its own, as PSDK's link task polls UartReadData. Seeking a null
 * handle fails at once. Signals `arg` (a sem_t) once running. */
void *dji_psdk_rs_test_polling_task(void *arg)
{
    sem_post(arg);
    for (;;) {
        dji_psdk_rs_file_seek(NULL, 0);
    }
    return NULL;
}
