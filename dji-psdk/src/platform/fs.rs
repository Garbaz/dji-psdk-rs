//! The built-in file system handler, on `std::fs`.
//!
//! PSDK documents these functions only by their names and signatures, so
//! they do what the names say, using the usual POSIX semantics.

use core::ffi::{CStr, c_char};
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions, ReadDir};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::Mutex;
use std::time::SystemTime;

use super::handles::Handles;
use super::io_code;
use crate::ffi::{Code, code, guard};
use crate::sys::{self, T_DjiDirHandle, T_DjiFileHandle, T_DjiFileInfo, T_DjiTime};
use crate::{Result, check};

/// The files and directories PSDK has open.
static FILES: Handles<File> = Handles::new();
static DIRS: Handles<Mutex<ReadDir>> = Handles::new();

fronts! {
    dji_psdk_rs_file_open, dji_psdk_rs_set_file_open:
        fn(*const c_char, *const c_char, *mut T_DjiFileHandle);
    dji_psdk_rs_file_close, dji_psdk_rs_set_file_close: fn(T_DjiFileHandle);
    dji_psdk_rs_file_write, dji_psdk_rs_set_file_write:
        fn(T_DjiFileHandle, *const u8, u32, *mut u32);
    dji_psdk_rs_file_read, dji_psdk_rs_set_file_read: fn(T_DjiFileHandle, *mut u8, u32, *mut u32);
    dji_psdk_rs_file_seek, dji_psdk_rs_set_file_seek: fn(T_DjiFileHandle, u32);
    dji_psdk_rs_file_sync, dji_psdk_rs_set_file_sync: fn(T_DjiFileHandle);
    dji_psdk_rs_dir_open, dji_psdk_rs_set_dir_open: fn(*const c_char, *mut T_DjiDirHandle);
    dji_psdk_rs_dir_close, dji_psdk_rs_set_dir_close: fn(T_DjiDirHandle);
    dji_psdk_rs_dir_read, dji_psdk_rs_set_dir_read: fn(T_DjiDirHandle, *mut T_DjiFileInfo);
    dji_psdk_rs_mkdir, dji_psdk_rs_set_mkdir: fn(*const c_char);
    dji_psdk_rs_unlink, dji_psdk_rs_set_unlink: fn(*const c_char);
    dji_psdk_rs_rename, dji_psdk_rs_set_rename: fn(*const c_char, *const c_char);
    dji_psdk_rs_stat, dji_psdk_rs_set_stat: fn(*const c_char, *mut T_DjiFileInfo);
}

pub(super) fn install() -> Result<()> {
    set_fronts();
    let handler = sys::T_DjiFileSystemHandler {
        FileOpen: Some(dji_psdk_rs_file_open),
        FileClose: Some(dji_psdk_rs_file_close),
        FileWrite: Some(dji_psdk_rs_file_write),
        FileRead: Some(dji_psdk_rs_file_read),
        FileSeek: Some(dji_psdk_rs_file_seek),
        FileSync: Some(dji_psdk_rs_file_sync),
        DirOpen: Some(dji_psdk_rs_dir_open),
        DirClose: Some(dji_psdk_rs_dir_close),
        DirRead: Some(dji_psdk_rs_dir_read),
        Mkdir: Some(dji_psdk_rs_mkdir),
        Unlink: Some(dji_psdk_rs_unlink),
        Rename: Some(dji_psdk_rs_rename),
        Stat: Some(dji_psdk_rs_stat),
    };
    // SAFETY: PSDK copies the table; the functions stay valid forever.
    check(unsafe { sys::DjiPlatform_RegFileSystemHandler(&handler) })
}

/// Sets the Rust functions behind the C fronts. The functions are not
/// generic, so setting them again changes nothing.
pub(super) fn set_fronts() {
    // SAFETY: the setters only store the function pointers.
    unsafe {
        dji_psdk_rs_set_file_open(file_open);
        dji_psdk_rs_set_file_close(file_close);
        dji_psdk_rs_set_file_write(file_write);
        dji_psdk_rs_set_file_read(file_read);
        dji_psdk_rs_set_file_seek(file_seek);
        dji_psdk_rs_set_file_sync(file_sync);
        dji_psdk_rs_set_dir_open(dir_open);
        dji_psdk_rs_set_dir_close(dir_close);
        dji_psdk_rs_set_dir_read(dir_read);
        dji_psdk_rs_set_mkdir(mkdir);
        dji_psdk_rs_set_unlink(unlink);
        dji_psdk_rs_set_rename(rename);
        dji_psdk_rs_set_stat(stat);
    }
}

/// Returns the C string `p` as a path.
///
/// # Safety
///
/// `p` must be null or a valid NUL-terminated string that outlives `'a`.
unsafe fn path<'a>(p: *const c_char) -> Result<&'a Path, Code> {
    if p.is_null() {
        return Err(code::INVALID_PARAMETER);
    }
    // SAFETY: by the caller.
    let bytes = unsafe { CStr::from_ptr(p) }.to_bytes();
    Ok(Path::new(OsStr::from_bytes(bytes)))
}

/// Returns the out parameter `p` as a reference.
///
/// # Safety
///
/// `p` must be null or a pointer to `T` that is valid during `'a`.
unsafe fn out<'a, T>(p: *mut T) -> Result<&'a mut T, Code> {
    // SAFETY: by the caller.
    unsafe { p.as_mut() }.ok_or(code::INVALID_PARAMETER)
}

/// Returns the open options for a C `fopen` mode string, such as `r`, `w+`
/// or `ab`.
fn open_options(mode: &[u8]) -> Option<OpenOptions> {
    let plus = mode.contains(&b'+');
    let mut o = OpenOptions::new();
    match mode.first()? {
        b'r' => o.read(true).write(plus),
        b'w' => o.write(true).create(true).truncate(true).read(plus),
        b'a' => o.append(true).create(true).read(plus),
        _ => return None,
    };
    if mode.contains(&b'x') {
        o.create_new(true);
    }
    Some(o)
}

unsafe extern "C" fn file_open(
    name: *const c_char,
    mode: *const c_char,
    handle: *mut T_DjiFileHandle,
) -> Code {
    guard("FileOpen", || {
        // SAFETY: PSDK passes valid strings and an out pointer.
        let (name, handle) = unsafe { (path(name)?, out(handle)?) };
        // SAFETY: PSDK passes a valid mode string.
        let mode = unsafe { path(mode)? }.as_os_str().as_bytes();
        let options = open_options(mode).ok_or(code::INVALID_PARAMETER)?;
        let file = options
            .open(name)
            .map_err(|e| io_code(&format!("opening {}", name.display()), &e))?;
        *handle = FILES.open(file);
        Ok(())
    })
}

unsafe extern "C" fn file_close(handle: T_DjiFileHandle) -> Code {
    guard("FileClose", || FILES.close(handle))
}

/// Writes all of `buf`, like `fwrite`.
unsafe extern "C" fn file_write(
    handle: T_DjiFileHandle,
    buf: *const u8,
    len: u32,
    real_len: *mut u32,
) -> Code {
    guard("FileWrite", || {
        let file = FILES.get(handle)?;
        // SAFETY: PSDK passes a valid out pointer.
        let real_len = unsafe { out(real_len)? };
        if buf.is_null() {
            return Err(code::INVALID_PARAMETER);
        }
        // SAFETY: PSDK passes `len` readable bytes, and `buf` is not null.
        let buf = unsafe { core::slice::from_raw_parts(buf, len as usize) };
        (&*file)
            .write_all(buf)
            .map_err(|e| io_code("FileWrite", &e))?;
        *real_len = len;
        Ok(())
    })
}

/// Reads until `len` bytes or end of file, like `fread`.
unsafe extern "C" fn file_read(
    handle: T_DjiFileHandle,
    buf: *mut u8,
    len: u32,
    real_len: *mut u32,
) -> Code {
    guard("FileRead", || {
        let file = FILES.get(handle)?;
        // SAFETY: PSDK passes a valid out pointer.
        let real_len = unsafe { out(real_len)? };
        if buf.is_null() {
            return Err(code::INVALID_PARAMETER);
        }
        // SAFETY: PSDK passes `len` writable bytes, and `buf` is not null.
        let buf = unsafe { core::slice::from_raw_parts_mut(buf, len as usize) };
        let mut n = 0;
        while n < buf.len() {
            match (&*file).read(&mut buf[n..]) {
                Ok(0) => break,
                Ok(k) => n += k,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(io_code("FileRead", &e)),
            }
        }
        *real_len = n as u32;
        Ok(())
    })
}

unsafe extern "C" fn file_seek(handle: T_DjiFileHandle, offset: u32) -> Code {
    guard("FileSeek", || {
        let file = FILES.get(handle)?;
        (&*file)
            .seek(SeekFrom::Start(offset.into()))
            .map_err(|e| io_code("FileSeek", &e))?;
        Ok(())
    })
}

/// Flushes the file's data to the storage device, like `fdatasync`.
///
/// PSDK writes files such as firmware upgrades, which must survive the
/// reboot that follows.
unsafe extern "C" fn file_sync(handle: T_DjiFileHandle) -> Code {
    guard("FileSync", || {
        let file = FILES.get(handle)?;
        file.sync_data().map_err(|e| io_code("FileSync", &e))
    })
}

unsafe extern "C" fn dir_open(dir: *const c_char, handle: *mut T_DjiDirHandle) -> Code {
    guard("DirOpen", || {
        // SAFETY: PSDK passes a valid string and out pointer.
        let (dir, handle) = unsafe { (path(dir)?, out(handle)?) };
        let entries = fs::read_dir(dir)
            .map_err(|e| io_code(&format!("opening directory {}", dir.display()), &e))?;
        *handle = DIRS.open(Mutex::new(entries));
        Ok(())
    })
}

unsafe extern "C" fn dir_close(handle: T_DjiDirHandle) -> Code {
    guard("DirClose", || DIRS.close(handle))
}

/// Reads the next directory entry into `info`: its name and whether it is a
/// directory.
///
/// `.` and `..` are skipped. The end of the directory is reported as
/// `NOT_FOUND`, as the interface has no other way to signal it.
unsafe extern "C" fn dir_read(handle: T_DjiDirHandle, info: *mut T_DjiFileInfo) -> Code {
    guard("DirRead", || {
        let entries = DIRS.get(handle)?;
        // SAFETY: PSDK passes a valid out pointer.
        let info = unsafe { out(info)? };
        let mut entries = entries.lock().unwrap_or_else(|e| e.into_inner());
        let entry = match entries.next() {
            None => return Err(code::NOT_FOUND),
            Some(entry) => entry.map_err(|e| io_code("DirRead", &e))?,
        };
        info.isDir = entry.file_type().is_ok_and(|t| t.is_dir());
        copy_c_string(&mut info.path, entry.file_name().as_bytes());
        Ok(())
    })
}

/// Copies `src` into `dst` as a NUL-terminated string, truncating if needed.
fn copy_c_string(dst: &mut [c_char], src: &[u8]) {
    let n = src.len().min(dst.len() - 1);
    for (d, s) in dst.iter_mut().zip(&src[..n]) {
        *d = *s as c_char;
    }
    dst[n] = 0;
}

/// Creates a directory with the default permissions, as restricted by the
/// umask.
unsafe extern "C" fn mkdir(dir: *const c_char) -> Code {
    guard("Mkdir", || {
        // SAFETY: PSDK passes a valid string.
        let dir = unsafe { path(dir)? };
        fs::create_dir(dir)
            .map_err(|e| io_code(&format!("creating directory {}", dir.display()), &e))
    })
}

/// Removes a file, or an empty directory if the path ends in `/`.
unsafe extern "C" fn unlink(target: *const c_char) -> Code {
    guard("Unlink", || {
        // SAFETY: PSDK passes a valid string.
        let target = unsafe { path(target)? };
        if target.as_os_str().as_bytes().ends_with(b"/") {
            fs::remove_dir(target)
        } else {
            fs::remove_file(target)
        }
        .map_err(|e| io_code(&format!("removing {}", target.display()), &e))
    })
}

unsafe extern "C" fn rename(from: *const c_char, to: *const c_char) -> Code {
    guard("Rename", || {
        // SAFETY: PSDK passes valid strings.
        let (from, to) = unsafe { (path(from)?, path(to)?) };
        fs::rename(from, to).map_err(|e| {
            io_code(
                &format!("renaming {} to {}", from.display(), to.display()),
                &e,
            )
        })
    })
}

/// Reads a file's size, whether it is a directory, and its times into
/// `info`.
///
/// Both times are the modification time, as Linux has no reliable creation
/// time. They are local time with years counted from 1980, as in FAT file
/// systems. `T_DjiTime` is undocumented, and DJI's Linux sample, which
/// counts years this way, is the only evidence of what PSDK expects.
unsafe extern "C" fn stat(target: *const c_char, info: *mut T_DjiFileInfo) -> Code {
    guard("Stat", || {
        // SAFETY: PSDK passes a valid string and out pointer.
        let (target, info) = unsafe { (path(target)?, out(info)?) };
        let meta =
            fs::metadata(target).map_err(|e| io_code(&format!("stat {}", target.display()), &e))?;
        info.size = meta.len().try_into().unwrap_or(u32::MAX);
        info.isDir = meta.is_dir();
        let time = meta
            .modified()
            .map(local_time)
            .unwrap_or(None)
            .unwrap_or_default();
        info.createTime = time;
        info.modifyTime = time;
        Ok(())
    })
}

fn local_time(t: SystemTime) -> Option<T_DjiTime> {
    let secs: libc::time_t = match t.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(d) => d.as_secs().try_into().ok()?,
        Err(_) => return None,
    };
    // SAFETY: `tm` is plain data; localtime_r only writes to it.
    let mut tm: libc::tm = unsafe { core::mem::zeroed() };
    // SAFETY: both pointers are valid for the call.
    if unsafe { libc::localtime_r(&secs, &mut tm) }.is_null() {
        return None;
    }
    Some(T_DjiTime {
        year: (tm.tm_year + 1900 - 1980).clamp(0, u16::MAX.into()) as u16,
        month: (tm.tm_mon + 1) as u8,
        day: tm.tm_mday as u8,
        hour: tm.tm_hour as u8,
        minute: tm.tm_min as u8,
        second: tm.tm_sec as u8,
    })
}

#[cfg(test)]
mod tests {
    use core::ptr;
    use std::ffi::CString;

    use super::*;

    fn c(p: &Path) -> CString {
        CString::new(p.as_os_str().as_bytes()).unwrap()
    }

    fn file_info() -> T_DjiFileInfo {
        // SAFETY: plain data.
        unsafe { core::mem::zeroed() }
    }

    /// The file system functions as PSDK uses them, including its conventions:
    /// `NOT_FOUND` for missing paths and at the end of a directory, unlink of a
    /// directory given with a trailing slash, and years counted from 1980.
    #[test]
    fn file_round_trip_and_directory_ops() {
        // Removed with everything in it when the test ends, also on failure.
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("root");
        let sub = dir.join("sub");
        let file_a = sub.join("a.bin");
        let file_b = sub.join("b.bin");
        // SAFETY: the strings and out pointers are valid for each call, and
        // every handle is used between its open and its close.
        unsafe {
            assert_eq!(mkdir(c(&dir).as_ptr()), code::SUCCESS);
            assert_eq!(mkdir(c(&sub).as_ptr()), code::SUCCESS);

            let mut h = ptr::null_mut();
            let mut n = 0;
            assert_eq!(
                file_open(c(&file_a).as_ptr(), c"wb".as_ptr(), &mut h),
                code::SUCCESS
            );
            assert_eq!(
                file_write(h, b"0123456789".as_ptr(), 10, &mut n),
                code::SUCCESS
            );
            assert_eq!(n, 10);
            assert_eq!(file_sync(h), code::SUCCESS);
            assert_eq!(file_close(h), code::SUCCESS);

            let mut buf = [0u8; 16];
            assert_eq!(
                file_open(c(&file_a).as_ptr(), c"rb".as_ptr(), &mut h),
                code::SUCCESS
            );
            assert_eq!(file_seek(h, 4), code::SUCCESS);
            assert_eq!(file_read(h, buf.as_mut_ptr(), 16, &mut n), code::SUCCESS);
            assert_eq!(&buf[..n as usize], b"456789");
            assert_eq!(file_close(h), code::SUCCESS);

            let mut info = file_info();
            assert_eq!(stat(c(&file_a).as_ptr(), &mut info), code::SUCCESS);
            assert_eq!(info.size, 10);
            assert!(!info.isDir);
            assert!(info.modifyTime.year >= 2024 - 1980);

            assert_eq!(
                rename(c(&file_a).as_ptr(), c(&file_b).as_ptr()),
                code::SUCCESS
            );

            let mut d = ptr::null_mut();
            assert_eq!(dir_open(c(&sub).as_ptr(), &mut d), code::SUCCESS);
            let mut info = file_info();
            assert_eq!(dir_read(d, &mut info), code::SUCCESS);
            assert_eq!(CStr::from_ptr(info.path.as_ptr()), c"b.bin");
            assert!(!info.isDir);
            assert_eq!(dir_read(d, &mut info), code::NOT_FOUND);
            assert_eq!(dir_close(d), code::SUCCESS);

            assert_eq!(unlink(c(&file_b).as_ptr()), code::SUCCESS);
            let sub_slash = CString::new(format!("{}/", sub.display())).unwrap();
            assert_eq!(unlink(sub_slash.as_ptr()), code::SUCCESS);
            assert_eq!(stat(c(&sub).as_ptr(), &mut info), code::NOT_FOUND);
            assert_eq!(unlink(c(&dir.join("missing")).as_ptr()), code::NOT_FOUND);
        }
    }

    /// Strings copied into PSDK's buffers are cut to fit and stay NUL-terminated.
    #[test]
    fn c_string_truncates() {
        let mut dst = [1 as c_char; 4];
        copy_c_string(&mut dst, b"abcdef");
        assert_eq!(dst, [b'a' as c_char, b'b' as c_char, b'c' as c_char, 0]);
    }
}
