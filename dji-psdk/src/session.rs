//! Initializing and starting PSDK.

use core::fmt;
use core::sync::atomic::{AtomicBool, Ordering};
use std::ffi::CString;

use crate::module;
use crate::platform::Platform;
use crate::sys;
use crate::{Error, Result, check};

/// Your app's credentials from the [DJI developer site](https://developer.dji.com/user/apps/),
/// and a baud rate for PSDK.
///
/// The length limits are those of PSDK's fields for the values.
/// [`PsdkBuilder::init`] returns [`Error::InvalidArgument`] if a value does
/// not fit.
#[derive(Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AppInfo {
    /// The app name, at most 31 bytes.
    pub name: String,
    /// The app ID, at most 16 bytes.
    pub id: String,
    /// The app key, at most 32 bytes.
    pub key: String,
    /// The app license, at most 512 bytes.
    pub license: String,
    /// The email address of the developer account, at most 63 bytes.
    pub developer_account: String,
    /// The baud rate PSDK is given in [`sys::T_DjiUserInfo`], at most 7
    /// digits.
    ///
    /// PSDK chooses the rate it opens the serial port at, and passes it to
    /// [`Uart::open`](crate::platform::Uart::open). It may differ from this
    /// value.
    pub baud_rate: u32,
}

/// Does not print the key and the license.
impl fmt::Debug for AppInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppInfo")
            .field("name", &self.name)
            .field("id", &self.id)
            .field("key", &"<redacted>")
            .field("license", &"<redacted>")
            .field("developer_account", &self.developer_account)
            .field("baud_rate", &self.baud_rate)
            .finish()
    }
}

/// The payload's firmware version, shown in DJI Pilot.
///
/// Each part is 0 to 99. [`PsdkBuilder::init`] returns
/// [`Error::InvalidArgument`] otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FirmwareVersion {
    pub major: u8,
    pub minor: u8,
    pub modify: u8,
    pub debug: u8,
}

/// PSDK after it has started, with the [tokens](module) of the consumer
/// modules.
///
/// There is at most one `Psdk` per process. Move a token out of it to open
/// its module, for example with `dji-psdk-telemetry`:
///
/// ```no_run
/// # fn run(psdk: dji_psdk::Psdk) {
/// let token: dji_psdk::module::FcSubscription = psdk.fc_subscription;
/// // let telemetry = dji_psdk_telemetry::Telemetry::open(token)?;
/// # }
/// ```
///
/// Tokens can be sent to other threads. Fields for more modules are added
/// as crates for them appear.
///
/// PSDK cannot be shut down: it runs until the process exits, because
/// `DjiCore_DeInit` does not work reliably
/// ([dji-sdk/Payload-SDK#482](https://github.com/dji-sdk/Payload-SDK/issues/482)).
// `DjiCore_DeInit` crashed until PSDK 3.11.1 and still fails on later
// versions (see the issue), and DJI's newer samples exit the process
// instead, so this crate offers no shutdown.
#[derive(Debug)]
#[non_exhaustive]
pub struct Psdk {
    pub fc_subscription: module::FcSubscription,
    pub flight_controller: module::FlightController,
    pub camera_manager: module::CameraManager,
    pub gimbal_manager: module::GimbalManager,
}

/// The [tokens](module) of the payload-side modules, available inside
/// [`PsdkSetup::start_with`] only.
///
/// Fields for more modules are added as crates for them appear.
#[derive(Debug)]
#[non_exhaustive]
pub struct PayloadModules<'setup> {
    pub payload_camera: module::PayloadCamera<'setup>,
    pub widget: module::Widget<'setup>,
}

impl Psdk {
    /// Returns a builder for PSDK with the given platform and app.
    ///
    /// Nothing is registered with PSDK until [`PsdkBuilder::init`].
    pub fn builder(platform: Platform, app: AppInfo) -> PsdkBuilder {
        PsdkBuilder {
            platform,
            app,
            firmware_version: None,
            serial_number: None,
            alias: None,
        }
    }
}

/// A builder for [`Psdk`], created by [`Psdk::builder`].
#[derive(Debug)]
#[must_use = "PSDK is not initialized until `init` is called"]
pub struct PsdkBuilder {
    platform: Platform,
    app: AppInfo,
    firmware_version: Option<FirmwareVersion>,
    serial_number: Option<String>,
    alias: Option<String>,
}

impl PsdkBuilder {
    /// Sets the payload's firmware version, shown in DJI Pilot.
    pub fn firmware_version(mut self, version: FirmwareVersion) -> Self {
        self.firmware_version = Some(version);
        self
    }

    /// Sets the payload's serial number, shown in DJI Pilot. At most 32
    /// bytes.
    pub fn serial_number(mut self, serial_number: impl Into<String>) -> Self {
        self.serial_number = Some(serial_number.into());
        self
    }

    /// Sets an alias that DJI Pilot shows instead of the app name. At most
    /// 31 bytes.
    pub fn alias(mut self, alias: impl Into<String>) -> Self {
        self.alias = Some(alias.into());
        self
    }

    /// Initializes PSDK and connects to the aircraft.
    ///
    /// Registers the [platform](crate::platform), forwards PSDK's log output
    /// to the [`log`] crate with the target `psdk`, and calls
    /// [`sys::DjiCore_Init`]. This blocks until PSDK has identified the
    /// aircraft.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidArgument`] if a value does not fit PSDK's limits.
    ///   This is checked first, so `init` can be called again.
    /// - [`Error::AlreadyInitialized`] if `init` got past that check before
    ///   in this process, whether it succeeded or not. PSDK's state is
    ///   unknown after a failure, so it is not initialized again.
    /// - [`Error::Psdk`] if PSDK fails to initialize.
    #[doc(alias = "DjiCore_Init")]
    pub fn init(self) -> Result<PsdkSetup> {
        let user_info = user_info(&self.app)?;
        let firmware_version = self.firmware_version.map(firmware_version).transpose()?;
        let serial_number = self
            .serial_number
            .map(|s| c_string("serial number", s, 32))
            .transpose()?;
        let alias = self.alias.map(|s| c_string("alias", s, 31)).transpose()?;

        claim_init()?;
        self.platform.install()?;
        logger::install()?;
        // SAFETY: the arguments are valid for the calls; PSDK copies them.
        unsafe {
            if let Some(v) = firmware_version {
                check(sys::DjiCore_SetFirmwareVersion(v))?;
            }
            if let Some(s) = &serial_number {
                check(sys::DjiCore_SetSerialNumber(s.as_ptr()))?;
            }
            check(sys::DjiCore_Init(&user_info))?;
            if let Some(a) = &alias {
                check(sys::DjiCore_SetAlias(a.as_ptr()))?;
            }
        }
        Ok(PsdkSetup { _private: () })
    }
}

/// PSDK after initialization, before it starts.
///
/// Payload-side modules, which provide functions of the payload to DJI
/// Pilot, are set up before PSDK starts, in
/// [`start_with`](Self::start_with). Without them, call
/// [`start`](Self::start).
#[derive(Debug)]
#[must_use = "PSDK is not started until `start` is called"]
pub struct PsdkSetup {
    _private: (),
}

impl PsdkSetup {
    /// Starts PSDK without payload-side modules.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Psdk`] if PSDK fails to start. PSDK cannot be
    /// started again in this process then.
    #[doc(alias = "DjiCore_ApplicationStart")]
    pub fn start(self) -> Result<Psdk> {
        self.start_with(|_| Ok::<_, Error>(()))
            .map(|(psdk, ())| psdk)
    }

    /// Sets up payload-side modules in `setup`, then starts PSDK.
    ///
    /// `setup` gets the [tokens](module) of the payload-side modules. They
    /// cannot leave the closure, so these modules cannot be set up after
    /// PSDK has started. What `setup` returns, typically the handles of the
    /// modules it opened, is returned with the [`Psdk`].
    ///
    /// # Errors
    ///
    /// Returns `setup`'s error if it fails, and [`Error::Psdk`], converted
    /// into `setup`'s error type, if PSDK fails to start. Either way, PSDK
    /// cannot be started again in this process.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # fn run(setup: dji_psdk::PsdkSetup) -> dji_psdk::Result<()> {
    /// let (psdk, widget) = setup.start_with(|payload| {
    ///     // A crate for the widget module would open it here and return
    ///     // its handle, e.g. `Widget::open(payload.widget, ...)`.
    ///     let _token = payload.widget;
    ///     Ok::<_, dji_psdk::Error>("the widget handle")
    /// })?;
    /// # Ok(()) }
    /// ```
    ///
    /// The tokens cannot leave the closure:
    ///
    /// ```compile_fail
    /// # fn run(setup: dji_psdk::PsdkSetup) -> dji_psdk::Result<()> {
    /// let (psdk, token) = setup.start_with(|payload| Ok::<_, dji_psdk::Error>(payload.widget))?;
    /// # Ok(()) }
    /// ```
    #[doc(alias = "DjiCore_ApplicationStart")]
    // The error type is `setup`'s, converted from ours, like diesel's
    // transactions: a closure that opens modules returns its crates' errors.
    pub fn start_with<R, E>(
        self,
        setup: impl for<'setup> FnOnce(PayloadModules<'setup>) -> core::result::Result<R, E>,
    ) -> core::result::Result<(Psdk, R), E>
    where
        E: From<Error>,
    {
        let r = setup(PayloadModules {
            payload_camera: module::PayloadCamera::new(),
            widget: module::Widget::new(),
        })?;
        // SAFETY: PSDK was initialized (this type exists only after init).
        check(unsafe { sys::DjiCore_ApplicationStart() })?;
        let psdk = Psdk {
            fc_subscription: module::FcSubscription::new(),
            flight_controller: module::FlightController::new(),
            camera_manager: module::CameraManager::new(),
            gimbal_manager: module::GimbalManager::new(),
        };
        Ok((psdk, r))
    }
}

static INITIALIZED: AtomicBool = AtomicBool::new(false);

fn claim_init() -> Result<()> {
    if INITIALIZED.swap(true, Ordering::SeqCst) {
        Err(Error::AlreadyInitialized)
    } else {
        Ok(())
    }
}

fn invalid(msg: String) -> Error {
    Error::InvalidArgument(msg)
}

/// Returns `value` as a C string of at most `max` bytes, not counting the
/// NUL.
fn c_string(what: &str, value: String, max: usize) -> Result<CString> {
    if value.len() > max {
        return Err(invalid(format!("{what} is longer than {max} bytes")));
    }
    CString::new(value).map_err(|_| invalid(format!("{what} contains a NUL byte")))
}

/// Copies `value` into a fixed-size field.
///
/// A `terminated` field keeps room for a NUL. The others may be filled
/// completely, as PSDK reads them by length.
fn fill(field: &mut [core::ffi::c_char], what: &str, value: &str, terminated: bool) -> Result<()> {
    let max = field.len() - usize::from(terminated);
    let bytes = value.as_bytes();
    if bytes.len() > max {
        return Err(invalid(format!("{what} is longer than {max} bytes")));
    }
    if bytes.contains(&0) {
        return Err(invalid(format!("{what} contains a NUL byte")));
    }
    for (dst, src) in field.iter_mut().zip(bytes) {
        *dst = *src as core::ffi::c_char;
    }
    Ok(())
}

fn user_info(app: &AppInfo) -> Result<sys::T_DjiUserInfo> {
    // SAFETY: plain data; all zeroes is a valid (empty) value.
    let mut info: sys::T_DjiUserInfo = unsafe { core::mem::zeroed() };
    // The header documents a terminating NUL for the name and the account.
    fill(&mut info.appName, "app name", &app.name, true)?;
    fill(&mut info.appId, "app ID", &app.id, false)?;
    fill(&mut info.appKey, "app key", &app.key, false)?;
    fill(&mut info.appLicense, "app license", &app.license, false)?;
    fill(
        &mut info.developerAccount,
        "developer account",
        &app.developer_account,
        true,
    )?;
    fill(
        &mut info.baudRate,
        "baud rate",
        &app.baud_rate.to_string(),
        false,
    )?;
    Ok(info)
}

fn firmware_version(v: FirmwareVersion) -> Result<sys::T_DjiFirmwareVersion> {
    if [v.major, v.minor, v.modify, v.debug]
        .iter()
        .any(|&p| p > 99)
    {
        return Err(invalid(format!(
            "firmware version parts must be 0 to 99, got {v:?}"
        )));
    }
    Ok(sys::T_DjiFirmwareVersion {
        majorVersion: v.major,
        minorVersion: v.minor,
        modifyVersion: v.modify,
        debugVersion: v.debug,
    })
}

/// Forwards PSDK's log output to the `log` crate.
mod logger {
    use log::{Level, LevelFilter};

    use crate::ffi::{Code, guard};
    use crate::{Result, check, sys};

    // PSDK keeps a pointer to the console it is given (it is not documented
    // whether it copies it), so it lives in a static.
    static mut CONSOLE: sys::T_DjiLoggerConsole = sys::T_DjiLoggerConsole {
        func: Some(console),
        consoleLevel: 0,
        isSupportColor: false,
    };

    /// Registers the logger with PSDK.
    ///
    /// Must be called at most once, before PSDK runs. The init flag ensures
    /// that.
    pub(super) fn install() -> Result<()> {
        // PSDK's own filter is set once, to the most verbose level this
        // build can log at all (the `log` crate's `max_level_*` and
        // `release_max_level_*` features). The `log!` call in `console`
        // applies the runtime level, so a logger set up or changed after
        // init still gets PSDK's output.
        let level = match log::STATIC_MAX_LEVEL {
            LevelFilter::Off => return Ok(()),
            LevelFilter::Error => {
                sys::E_DjiLoggerConsoleLogLevel_DJI_LOGGER_CONSOLE_LOG_LEVEL_ERROR
            }
            LevelFilter::Warn => sys::E_DjiLoggerConsoleLogLevel_DJI_LOGGER_CONSOLE_LOG_LEVEL_WARN,
            LevelFilter::Info => sys::E_DjiLoggerConsoleLogLevel_DJI_LOGGER_CONSOLE_LOG_LEVEL_INFO,
            LevelFilter::Debug | LevelFilter::Trace => {
                sys::E_DjiLoggerConsoleLogLevel_DJI_LOGGER_CONSOLE_LOG_LEVEL_DEBUG
            }
        };
        // SAFETY: nothing else accesses CONSOLE before PSDK has it, and
        // this runs once.
        unsafe {
            CONSOLE.consoleLevel = level as u8;
            check(sys::DjiLogger_AddConsole(&raw mut CONSOLE))
        }
    }

    unsafe extern "C" fn console(data: *const u8, len: u16) -> Code {
        guard("logger console", || {
            if data.is_null() {
                return Ok(());
            }
            // SAFETY: PSDK passes `len` readable bytes.
            let bytes = unsafe { core::slice::from_raw_parts(data, len.into()) };
            let text = String::from_utf8_lossy(bytes);
            for line in text.lines().filter(|l| !l.trim().is_empty()) {
                log::log!(target: "psdk", level_of(line), "{}", line.trim_end());
            }
            Ok(())
        })
    }

    /// Returns the level of one of PSDK's log lines.
    ///
    /// The lines carry their level as a tag such as `[Error]`. The rest of
    /// the format differs between PSDK versions.
    pub(super) fn level_of(line: &str) -> Level {
        [
            ("[Error]", Level::Error),
            ("[Warn]", Level::Warn),
            ("[Info]", Level::Info),
            ("[Debug]", Level::Debug),
        ]
        .into_iter()
        .filter_map(|(tag, level)| line.find(tag).map(|pos| (pos, level)))
        .min_by_key(|&(pos, _)| pos)
        .map_or(Level::Info, |(_, level)| level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> AppInfo {
        AppInfo {
            name: "test app".into(),
            id: "123456".into(),
            key: "0123456789abcdef0123456789abcdef".into(),
            license: "license".into(),
            developer_account: "dev@example.com".into(),
            baud_rate: 921_600,
        }
    }

    fn field(f: &[core::ffi::c_char]) -> Vec<u8> {
        f.iter().map(|&c| c as u8).take_while(|&b| b != 0).collect()
    }

    /// The app info lands in PSDK's fixed-size C fields. The 32-byte app key
    /// fills its field without a NUL, as PSDK reads it by length.
    #[test]
    fn user_info_is_filled() {
        let info = user_info(&app()).unwrap();
        assert_eq!(field(&info.appName), b"test app");
        // A 32-byte key fills its field completely; PSDK reads it by length.
        assert_eq!(field(&info.appKey), b"0123456789abcdef0123456789abcdef");
        assert_eq!(field(&info.baudRate), b"921600");
        assert_eq!(field(&info.developerAccount), b"dev@example.com");
    }

    /// Strings that do not fit PSDK's fields, counting the NUL, or contain one,
    /// are rejected instead of truncated.
    #[test]
    fn too_long_or_nul_strings_are_rejected() {
        let mut a = app();
        a.name = "x".repeat(32); // needs room for the NUL
        assert!(matches!(user_info(&a), Err(Error::InvalidArgument(_))));
        let mut a = app();
        a.key = "x".repeat(33);
        assert!(matches!(user_info(&a), Err(Error::InvalidArgument(_))));
        let mut a = app();
        a.id = "12\u{0}3".into();
        assert!(matches!(user_info(&a), Err(Error::InvalidArgument(_))));
        assert!(c_string("alias", "x".repeat(32), 31).is_err());
        assert!(c_string("alias", "x".repeat(31), 31).is_ok());
    }

    /// `Debug` of the app info does not print the key or license.
    #[test]
    fn debug_hides_secrets() {
        let s = format!("{:?}", app());
        assert!(!s.contains("0123456789abcdef") && !s.contains("license\""));
        assert!(s.contains("test app"));
    }

    /// Log levels are found in PSDK's real line formats, sampled from two
    /// PSDK versions, also when a later tag appears in the message.
    #[test]
    fn log_levels_are_read_from_tags() {
        use log::Level;
        let old = "[13.205][core]-[Info]-[DjiCore_Init:174) Identify AircraftType";
        let new = "04-23 13:54:23.796   linker   [Error]   dji_command.c:769  Do not find";
        assert_eq!(logger::level_of(old), Level::Info);
        assert_eq!(logger::level_of(new), Level::Error);
        assert_eq!(
            logger::level_of("[1.0][x]-[Warn]-[f:1) says [Error] later"),
            Level::Warn
        );
        assert_eq!(logger::level_of("no tag"), Level::Info);
    }
}
