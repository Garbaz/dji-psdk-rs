//! The telemetry topics and their data types.
//!
//! The table below is generated from the `@datastruct` tags in DJI's
//! headers; the test at the end checks it against the bindings of the PSDK
//! version in use (completeness, data types, and that every data type is
//! plain data, which reading it from bytes relies on).

use super::Topic;
use crate::sys;
use sealed::TopicState;

/// Not nameable outside the crate, which seals [`Topic`].
pub(super) mod sealed {
    use crate::callback::CallbackSlot;
    use crate::telemetry::RawCallback;

    pub trait Sealed {
        const ID: crate::sys::E_DjiFcSubscriptionTopic;
        const NAME: &'static str;
        fn state() -> &'static TopicState;
    }

    /// What the crate keeps per topic.
    pub struct TopicState {
        /// Whether the topic is subscribed. Only changed through the single
        /// `Telemetry` handle, which is `!Sync`.
        pub(crate) subscribed: core::sync::atomic::AtomicBool,
        pub(crate) callback: CallbackSlot<RawCallback>,
    }

    impl TopicState {
        pub(super) const fn new() -> Self {
            Self {
                subscribed: core::sync::atomic::AtomicBool::new(false),
                callback: CallbackSlot::new(),
            }
        }
    }
}

macro_rules! topics {
    ($( $(#[$cfg:meta])* $name:ident = $id:ident => $data:ident; )*) => {
        $(
            $(#[$cfg])*
            #[doc = concat!("Topic `", stringify!($id), "`, data [`", stringify!($data), "`](sys::", stringify!($data), ").")]
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
            pub enum $name {}

            $(#[$cfg])*
            impl sealed::Sealed for $name {
                const ID: sys::E_DjiFcSubscriptionTopic = sys::$id;
                const NAME: &'static str = stringify!($name);
                fn state() -> &'static TopicState {
                    static STATE: TopicState = TopicState::new();
                    &STATE
                }
            }

            $(#[$cfg])*
            impl Topic for $name {
                type Data = sys::$data;
            }
        )*

        /// Calls `f` with the state of every topic.
        pub(super) fn for_each_state(mut f: impl FnMut(&'static TopicState)) {
            $(
                $(#[$cfg])*
                f(<$name as sealed::Sealed>::state());
            )*
        }

        /// (constant name, data type name) of every topic, for the test.
        #[cfg(test)]
        fn table() -> Vec<(&'static str, &'static str)> {
            #[allow(unused_mut)]
            let mut v = Vec::new();
            $(
                $(#[$cfg])*
                v.push((stringify!($id), stringify!($data)));
            )*
            v
        }
    };
}

topics! {
    Quaternion = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_QUATERNION => T_DjiFcSubscriptionQuaternion;
    AccelerationGround = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_ACCELERATION_GROUND => T_DjiFcSubscriptionAccelerationGround;
    AccelerationBody = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_ACCELERATION_BODY => T_DjiFcSubscriptionAccelerationBody;
    AccelerationRaw = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_ACCELERATION_RAW => T_DjiFcSubscriptionAccelerationRaw;
    Velocity = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_VELOCITY => T_DjiFcSubscriptionVelocity;
    AngularRateFusioned = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_ANGULAR_RATE_FUSIONED => T_DjiFcSubscriptionAngularRateFusioned;
    AngularRateRaw = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_ANGULAR_RATE_RAW => T_DjiFcSubscriptionAngularRateRaw;
    AltitudeFused = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_ALTITUDE_FUSED => T_DjiFcSubscriptionAltitudeFused;
    AltitudeBarometer = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_ALTITUDE_BAROMETER => T_DjiFcSubscriptionAltitudeBarometer;
    AltitudeOfHomepoint = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_ALTITUDE_OF_HOMEPOINT => T_DjiFcSubscriptionAltitudeOfHomePoint;
    HeightFusion = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_HEIGHT_FUSION => T_DjiFcSubscriptionHeightFusion;
    HeightRelative = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_HEIGHT_RELATIVE => T_DjiFcSubscriptionHeightRelative;
    PositionFused = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_POSITION_FUSED => T_DjiFcSubscriptionPositionFused;
    GpsDate = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GPS_DATE => T_DjiFcSubscriptionGpsDate;
    GpsTime = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GPS_TIME => T_DjiFcSubscriptionGpsTime;
    GpsPosition = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GPS_POSITION => T_DjiFcSubscriptionGpsPosition;
    GpsVelocity = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GPS_VELOCITY => T_DjiFcSubscriptionGpsVelocity;
    GpsDetails = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GPS_DETAILS => T_DjiFcSubscriptionGpsDetails;
    GpsSignalLevel = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GPS_SIGNAL_LEVEL => T_DjiFcSubscriptionGpsSignalLevel;
    RtkPosition = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_RTK_POSITION => T_DjiFcSubscriptionRtkPosition;
    RtkVelocity = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_RTK_VELOCITY => T_DjiFcSubscriptionRtkVelocity;
    RtkYaw = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_RTK_YAW => T_DjiFcSubscriptionRtkYaw;
    RtkPositionInfo = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_RTK_POSITION_INFO => T_DjiFcSubscriptionRtkPositionInfo;
    RtkYawInfo = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_RTK_YAW_INFO => T_DjiFcSubscriptionRtkYawInfo;
    Compass = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_COMPASS => T_DjiFcSubscriptionCompass;
    Rc = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_RC => T_DjiFcSubscriptionRC;
    GimbalAngles = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GIMBAL_ANGLES => T_DjiFcSubscriptionGimbalAngles;
    GimbalStatus = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GIMBAL_STATUS => T_DjiFcSubscriptionGimbalStatus;
    StatusFlight = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_STATUS_FLIGHT => T_DjiFcSubscriptionFlightStatus;
    StatusDisplaymode = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_STATUS_DISPLAYMODE => T_DjiFcSubscriptionDisplaymode;
    StatusLandinggear = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_STATUS_LANDINGGEAR => T_DjiFcSubscriptionLandinggear;
    StatusMotorStartError = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_STATUS_MOTOR_START_ERROR => T_DjiFcSubscriptionMotorStartError;
    BatteryInfo = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_BATTERY_INFO => T_DjiFcSubscriptionWholeBatteryInfo;
    ControlDevice = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_CONTROL_DEVICE => T_DjiFcSubscriptionControlDevice;
    HardSync = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_HARD_SYNC => T_DjiFcSubscriptionHardSync;
    GpsControlLevel = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GPS_CONTROL_LEVEL => T_DjiFcSubscriptionGpsControlLevel;
    RcWithFlagData = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_RC_WITH_FLAG_DATA => T_DjiFcSubscriptionRCWithFlagData;
    EscData = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_ESC_DATA => T_DjiFcSubscriptionEscData;
    RtkConnectStatus = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_RTK_CONNECT_STATUS => T_DjiFcSubscriptionRTKConnectStatus;
    GimbalControlMode = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GIMBAL_CONTROL_MODE => T_DjiFcSubscriptionGimbalControlMode;
    FlightAnomaly = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_FLIGHT_ANOMALY => T_DjiFcSubscriptionFlightAnomaly;
    PositionVo = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_POSITION_VO => T_DjiFcSubscriptionPositionVO;
    AvoidData = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_AVOID_DATA => T_DjiFcSubscriptionAvoidData;
    HomePointSetStatus = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_HOME_POINT_SET_STATUS => T_DjiFcSubscriptionHomePointSetStatus;
    HomePointInfo = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_HOME_POINT_INFO => T_DjiFcSubscriptionHomePointInfo;
    ThreeGimbalData = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_THREE_GIMBAL_DATA => T_DjiFcSubscriptionThreeGimbalData;
    BatterySingleInfoIndex1 = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_BATTERY_SINGLE_INFO_INDEX1 => T_DjiFcSubscriptionSingleBatteryInfo;
    BatterySingleInfoIndex2 = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_BATTERY_SINGLE_INFO_INDEX2 => T_DjiFcSubscriptionSingleBatteryInfo;
    ImuAttiNaviDataWithTimestamp = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_IMU_ATTI_NAVI_DATA_WITH_TIMESTAMP => T_DjiFcSubscriptionImuAttiNaviDataWithTimestamp;
    #[cfg(psdk_3_13)]
    GimbalAnglesOnPosNo1 = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GIMBAL_ANGLES_ON_POS_NO1 => T_DjiFcSubscriptionGimbalAngles;
    #[cfg(psdk_3_13)]
    GimbalAnglesOnPosNo2 = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GIMBAL_ANGLES_ON_POS_NO2 => T_DjiFcSubscriptionGimbalAngles;
    #[cfg(psdk_3_13)]
    GimbalAnglesOnPosNo3 = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GIMBAL_ANGLES_ON_POS_NO3 => T_DjiFcSubscriptionGimbalAngles;
    #[cfg(psdk_3_13)]
    GimbalAnglesOnPosNo4 = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GIMBAL_ANGLES_ON_POS_NO4 => T_DjiFcSubscriptionGimbalAngles;
    #[cfg(psdk_3_13)]
    GimbalAnglesOnPosNo5 = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GIMBAL_ANGLES_ON_POS_NO5 => T_DjiFcSubscriptionGimbalAngles;
    #[cfg(psdk_3_13)]
    GimbalAnglesOnPosNo6 = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GIMBAL_ANGLES_ON_POS_NO6 => T_DjiFcSubscriptionGimbalAngles;
    #[cfg(psdk_3_13)]
    GimbalAnglesOnPosNo7 = E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_GIMBAL_ANGLES_ON_POS_NO7 => T_DjiFcSubscriptionGimbalAngles;
}

#[cfg(test)]
mod tests {
    //! Checks the table against the bindings of the PSDK version in use.
    //! The bindings are parsed as text, which is enough for bindgen's
    //! regular output.

    use std::collections::BTreeMap;

    const PREFIX: &str = "pub const E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_";

    fn bindings() -> String {
        std::fs::read_to_string(env!("DJI_PSDK_BINDINGS")).expect("reading the bindings")
    }

    /// Topic constant -> data type from the `@datastruct` doc tags.
    fn topics_in_bindings(src: &str) -> BTreeMap<String, String> {
        let lines: Vec<&str> = src.lines().collect();
        let mut map = BTreeMap::new();
        for (i, line) in lines.iter().enumerate() {
            let Some(rest) = line.strip_prefix(PREFIX) else {
                continue;
            };
            let name = rest.split(':').next().unwrap().trim();
            if name == "TOTAL_NUMBER" {
                continue;
            }
            let doc = lines[i.saturating_sub(1)];
            let data = doc
                .split(r"@datastruct \\ref ")
                .nth(1)
                .map(|s| {
                    s.split(|c: char| !c.is_alphanumeric() && c != '_')
                        .next()
                        .unwrap()
                })
                .unwrap_or_else(|| panic!("no @datastruct for topic {name}"));
            map.insert(
                format!("E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_{name}"),
                data.to_owned(),
            );
        }
        map
    }

    #[test]
    fn table_matches_bindings() {
        let expected = topics_in_bindings(&bindings());
        let actual: BTreeMap<String, String> = super::table()
            .into_iter()
            .map(|(id, data)| (id.to_owned(), data.to_owned()))
            .collect();
        assert!(!expected.is_empty());
        assert_eq!(actual, expected);
    }

    /// The field types of `pub struct NAME { ... }` or `pub union NAME
    /// { ... }`, or the target of `pub type NAME = ...;`.
    enum Def<'a> {
        Fields(Vec<&'a str>),
        Alias(&'a str),
    }

    fn definition<'a>(src: &'a str, name: &str) -> Option<Def<'a>> {
        let alias = format!("pub type {name} = ");
        let heads = [
            format!("pub struct {name} {{"),
            format!("pub union {name} {{"),
        ];
        let mut lines = src.lines();
        while let Some(line) = lines.next() {
            if let Some(target) = line.strip_prefix(&alias) {
                return Some(Def::Alias(target.trim_end_matches(';')));
            }
            if heads.iter().any(|h| line == h) {
                let fields = lines
                    .by_ref()
                    .take_while(|l| *l != "}")
                    .filter_map(|l| l.trim().strip_prefix("pub "))
                    .map(|f| f.split_once(": ").unwrap().1.trim_end_matches(','))
                    .collect();
                return Some(Def::Fields(fields));
            }
        }
        None
    }

    /// Whether every bit pattern is a valid value of `ty`. A struct or union
    /// is if all its fields are (a union has no validity requirement of its
    /// own).
    fn is_plain_data(src: &str, ty: &str) -> bool {
        const PRIMITIVES: &[&str] = &[
            "u8",
            "u16",
            "u32",
            "u64",
            "i8",
            "i16",
            "i32",
            "i64",
            "f32",
            "f64",
            "::std::os::raw::c_char",
            "::std::os::raw::c_uint",
            "::std::os::raw::c_int",
            "::std::os::raw::c_ushort",
            "::std::os::raw::c_uchar",
        ];
        let ty = ty.trim();
        if PRIMITIVES.contains(&ty) {
            return true;
        }
        // Bitfields are stored as byte arrays.
        if ty.starts_with("__BindgenBitfieldUnit<[u8; ") {
            return true;
        }
        if let Some(inner) = ty.strip_prefix('[') {
            let elem = inner.rsplit_once(';').unwrap().0;
            return is_plain_data(src, elem);
        }
        match definition(src, ty) {
            Some(Def::Alias(target)) => is_plain_data(src, target),
            Some(Def::Fields(fields)) => fields.iter().all(|f| is_plain_data(src, f)),
            None => false,
        }
    }

    #[test]
    fn data_types_are_plain_data() {
        let src = bindings();
        for (id, data) in super::table() {
            assert!(
                is_plain_data(&src, data),
                "{data} (topic {id}) is not plain data"
            );
        }
        assert!(!is_plain_data(&src, "bool"));
    }
}
