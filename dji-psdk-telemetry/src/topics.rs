//! The telemetry topics and their data types.
//!
//! The table below is generated from the `@datastruct` tags in DJI's
//! headers. The compiler checks that every constant and data type exists in
//! the bindings of the PSDK version in use, and that every data type can be
//! read from bytes (`Topic::Data: FromBytes`).

use super::Topic;
use dji_psdk::sys;
use sealed::TopicState;

/// Not nameable outside the crate, which seals [`Topic`].
pub(super) mod sealed {
    use std::sync::{Mutex, MutexGuard, PoisonError};

    use crate::RawCallback;
    use dji_psdk::ffi::CallbackSlot;

    pub trait Sealed {
        const ID: dji_psdk::sys::E_DjiFcSubscriptionTopic;
        const NAME: &'static str;

        /// The state of the topic's PSDK ID, shared with any other topic
        /// that has the same ID.
        fn state() -> &'static TopicState {
            &super::STATES[Self::ID as usize]
        }
    }

    /// What the crate keeps per PSDK topic ID. PSDK subscribes by ID, so
    /// topics that share one (DJI gives two the same ID from PSDK 3.13 on)
    /// are subscribed one at a time.
    pub struct TopicState {
        /// The topic holding the subscription, if any. Only changed through
        /// the single `Telemetry` handle.
        subscriber: Mutex<Option<&'static str>>,
        pub(crate) callback: CallbackSlot<RawCallback>,
    }

    impl TopicState {
        pub(super) const fn new() -> Self {
            Self {
                subscriber: Mutex::new(None),
                callback: CallbackSlot::new(),
            }
        }

        pub(crate) fn subscriber(&self) -> MutexGuard<'_, Option<&'static str>> {
            // Never held across code that can panic; recover regardless.
            self.subscriber
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        }
    }
}

/// PSDK's topic IDs of the flight controller run from 0 to `TOTAL_NUMBER`.
const ID_COUNT: usize =
    sys::E_DjiFcSubscriptionTopic_DJI_FC_SUBSCRIPTION_TOPIC_TOTAL_NUMBER as usize;

static STATES: [TopicState; ID_COUNT] = [const { TopicState::new() }; ID_COUNT];

/// The state of every topic ID.
pub(super) fn states() -> &'static [TopicState] {
    &STATES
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
                const ID: sys::E_DjiFcSubscriptionTopic = {
                    assert!((sys::$id as usize) < ID_COUNT, "topic ID beyond TOTAL_NUMBER");
                    sys::$id
                };
                const NAME: &'static str = stringify!($name);
            }

            $(#[$cfg])*
            impl Topic for $name {
                type Data = sys::$data;
            }
        )*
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
