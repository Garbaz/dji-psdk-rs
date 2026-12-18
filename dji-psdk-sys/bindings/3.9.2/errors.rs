// Generated from DJI_ERROR_OBJECTS in dji_error.h by error_objects.rs.

pub static DJI_ERROR_OBJECTS: &[ErrorObject] = &[
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_SUCCESS as T_DjiReturnCode,
        description: "Execution successfully.",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_INVALID_REQUEST_PARAMETER
            as T_DjiReturnCode,
        description: "Request parameters are invalid.",
        suggestion: Some("Please double-check requested parameters."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_EXECUTING_HIGHER_PRIORITY_TASK
            as T_DjiReturnCode,
        description: "A higher priority task is being executed.",
        suggestion: Some("Please stop the higher priority task or try again later."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_NONSUPPORT as T_DjiReturnCode,
        description: "Operation is not supported.",
        suggestion: Some("Please check input parameters or contact DJI for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_TIMEOUT as T_DjiReturnCode,
        description: "Execution timeout.",
        suggestion: Some("Please contact DJI for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_MEMORY_ALLOC_FAILED
            as T_DjiReturnCode,
        description: "Memory allocation failed.",
        suggestion: Some("Please check system configure."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_INVALID_PARAMETER
            as T_DjiReturnCode,
        description: "Input parameters are invalid.",
        suggestion: Some("Please double-check requested parameters."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_NONSUPPORT_IN_CURRENT_STATE
            as T_DjiReturnCode,
        description: "Operation is not supported in current state.",
        suggestion: Some("Please try again later."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_SYSTEM_ERROR as T_DjiReturnCode,
        description: "System error.",
        suggestion: Some("Please contact DJI for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_HARDWARE_ERR as T_DjiReturnCode,
        description: "Hardware error.",
        suggestion: Some("Please contact DJI for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_INSUFFICIENT_ELECTRICITY
            as T_DjiReturnCode,
        description: "Low battery.",
        suggestion: Some("Please replacement battery for machine and try again."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_UNKNOWN as T_DjiReturnCode,
        description: "Unknown error.",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_NOT_FOUND as T_DjiReturnCode,
        description: "Parameters are not found.",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_OUT_OF_RANGE as T_DjiReturnCode,
        description: "Out of range.",
        suggestion: Some("Please check parameters."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_BUSY as T_DjiReturnCode,
        description: "System is busy.",
        suggestion: Some("Please try again later."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_DUPLICATE as T_DjiReturnCode,
        description: "Have existed the same object.",
        suggestion: Some("Please input valid parameters."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SYSTEM_MODULE_CODE_ADAPTER_NOT_MATCH
            as T_DjiReturnCode,
        description: "PSDK adapter do not meet requirements.",
        suggestion: Some("Please try again after replacing PSDK adapter."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MODULE_CODE_PITCH_REACH_POSITIVE_LIMIT
            as T_DjiReturnCode,
        description: "Pitch axis gimbal reach positive limit.",
        suggestion: Some("Please do not rotate towards positive direction."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MODULE_CODE_PITCH_REACH_NEGATIVE_LIMIT
            as T_DjiReturnCode,
        description: "Pitch axis gimbal reach negative limit.",
        suggestion: Some("Please do not rotate towards negative direction."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MODULE_CODE_ROLL_REACH_POSITIVE_LIMIT
            as T_DjiReturnCode,
        description: "Roll axis gimbal reach positive limit.",
        suggestion: Some("Please do not rotate towards positive direction."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MODULE_CODE_ROLL_REACH_NEGATIVE_LIMIT
            as T_DjiReturnCode,
        description: "Roll axis gimbal reach negative limit.",
        suggestion: Some("Please do not rotate towards negative direction."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MODULE_CODE_YAW_REACH_POSITIVE_LIMIT
            as T_DjiReturnCode,
        description: "Yaw axis gimbal reach positive limit.",
        suggestion: Some("Please do not rotate towards positive direction."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MODULE_CODE_YAW_REACH_NEGATIVE_LIMIT
            as T_DjiReturnCode,
        description: "Yaw axis gimbal reach negative limit.",
        suggestion: Some("Please do not rotate towards negative direction."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MODULE_CODE_NON_CONTROL_AUTHORITY
            as T_DjiReturnCode,
        description: "Current device do not have control authority of the gimbal.",
        suggestion: Some(
            "Please do not control gimbal with other devices that have high control priority simultaneously.",
        ),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_PAYLOAD_COLLABORATION_MODULE_CODE_POSITION_NOT_MATCH
            as T_DjiReturnCode,
        description: "Payload mount position do not meet requirements.",
        suggestion: Some(
            "Please read API and user documentation, ensuring input parameters satisfy requirements.",
        ),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_IDENTITY_MODULE_CODE_ACTIVATE_PARAMETER_ERROR
            as T_DjiReturnCode,
        description: "Activation parameter error.",
        suggestion: Some("Please check the validity of the activation parameters."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_IDENTITY_MODULE_CODE_ACTIVATE_ENCODE_ERROR
            as T_DjiReturnCode,
        description: "Activation encode error",
        suggestion: Some("Please check the validity of the activation parameters"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_IDENTITY_MODULE_CODE_ACTIVATE_NEW_DEVICE_ERROR
            as T_DjiReturnCode,
        description: "Activate a new device error",
        suggestion: Some(
            "\r\n* Double-check your app_id and app_key. Does it match with your DJI developer account?\r\n* If this is a new device or has been previously activated with another app_id and app_key, you need to activate it through the DJI Assistant 2 with Internet.\r\n* Please make sure you download the correct version of DJI Assistant 2 for your drone.\r\n",
        ),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_IDENTITY_MODULE_CODE_ACTIVATE_SOFTWARE_NOT_CONNECTED
            as T_DjiReturnCode,
        description: "Not connection to DJI Assistant 2.",
        suggestion: Some(
            "Please connect your drone to DJI Assistant 2 while activating the new device at first time.",
        ),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_IDENTITY_MODULE_CODE_ACTIVATE_NETWORK_ERROR
            as T_DjiReturnCode,
        description: "DJI Assistant 2 not connected to the internet.",
        suggestion: Some("Please activate through the DJI Assistant 2 with Internet"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_IDENTITY_MODULE_CODE_ACTIVATE_SERVER_ACCESS_REFUSED
            as T_DjiReturnCode,
        description: "DJI server refuse this activation request.",
        suggestion: Some("Please check the validity of the activation parameters."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_IDENTITY_MODULE_CODE_ACTIVATE_ACCESS_LEVEL_ERROR
            as T_DjiReturnCode,
        description: "Activate level error.",
        suggestion: Some("Please check your app_id level."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_IDENTITY_MODULE_CODE_ACTIVATE_OSDK_VERSION_ERROR
            as T_DjiReturnCode,
        description: "Activate a wrong osdk version",
        suggestion: Some(
            "Please check your OSDK version whether match the drone or not.",
        ),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SUBSCRIPTION_MODULE_CODE_INVALID_TOPIC_FREQ
            as T_DjiReturnCode,
        description: "Frequency of topic is invalid.",
        suggestion: Some(
            "Please read API and user documentation, ensuring input parameters satisfy requirements.",
        ),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SUBSCRIPTION_MODULE_CODE_TOPIC_DUPLICATE
            as T_DjiReturnCode,
        description: "Topic is subscribed repeatedly.",
        suggestion: Some("Please do not subscribe a topic repeatedly."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SUBSCRIPTION_MODULE_CODE_TOPIC_NOT_SUBSCRIBED
            as T_DjiReturnCode,
        description: "Requested topic have not been subscribed.",
        suggestion: Some("Please try to get value after subscribing topic."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SUBSCRIPTION_MODULE_CODE_TIMESTAMP_NOT_ENABLE
            as T_DjiReturnCode,
        description: "Requested topic do not have timestamp data. Did not enable timestamp when subscribe topic.",
        suggestion: Some("Please subscribe topic enabled timestamp."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_SUBSCRIPTION_MODULE_CODE_TOPIC_NOT_SUPPORTED
            as T_DjiReturnCode,
        description: "Requested topic is not supported.",
        suggestion: Some(
            "Please check the topic is supported or not on current aircraft version.",
        ),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_MOP_CHANNEL_MODULE_CODE_CONNECTION_CLOSE
            as T_DjiReturnCode,
        description: "Connection of channel is closed. The peer channel do not work or abnormally be closed.",
        suggestion: Some(
            "Please confirm state of the peer channel and reaccept the connection request of MSDK/OSDK",
        ),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_MODULE_CODE_RC_MODE_ERROR as T_DjiReturnCode,
        description: "RC_MODE_ERROR",
        suggestion: Some("Please check the RC mode"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_MODULE_CODE_RELEASE_CONTROL_SUCCESS
            as T_DjiReturnCode,
        description: "RELEASE_CONTROL_SUCCESS",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_MODULE_CODE_OBTAIN_CONTROL_SUCCESS
            as T_DjiReturnCode,
        description: "OBTAIN_CONTROL_SUCCESS",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_MODULE_CODE_OBTAIN_CONTROL_IN_PROGRESS
            as T_DjiReturnCode,
        description: "OBTAIN_CONTROL_IN_PROGRESS",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_MODULE_CODE_RELEASE_CONTROL_IN_PROGRESS
            as T_DjiReturnCode,
        description: "RELEASE_CONTROL_IN_PROGRESS",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_MODULE_CODE_RC_NEED_MODE_P as T_DjiReturnCode,
        description: "RC_NEED_MODE_P",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_MODULE_CODE_RC_NEED_MODE_F as T_DjiReturnCode,
        description: "RC_NEED_MODE_F",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_MODULE_CODE_PARAM_READ_WRITE_INVALID_PARAM
            as T_DjiReturnCode,
        description: "read or write invalid param",
        suggestion: Some("Please check hash value and param value"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_MODULE_CODE_IOC_OBTAIN_CONTROL_ERROR
            as T_DjiReturnCode,
        description: "IOC_OBTAIN_CONTROL_ERROR",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_MODULE_CODE_KEY_ERROR as T_DjiReturnCode,
        description: "Activate key error",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_MODULE_CODE_NO_AUTHORIZATION_ERROR
            as T_DjiReturnCode,
        description: "No authorization",
        suggestion: Some("Please finish activation firstly"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_MODULE_CODE_NO_RIGHTS_ERROR as T_DjiReturnCode,
        description: "No rights error",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_MODULE_CODE_SYSTEM_ERROR as T_DjiReturnCode,
        description: "Unknown system error",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_JOYSTICK_MODULE_OBTAIN_RELEASE_JOYSTICK_AUTH_SUCCESS
            as T_DjiReturnCode,
        description: "Obtain/Release joystick authority success",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_JOYSTICK_MODULE_DEVICE_NOT_ALLOW
            as T_DjiReturnCode,
        description: "The requesting device is not allowed to obtain/release joystick control authority, only support OSDK/MSDK",
        suggestion: Some("Please use right devices(OSDK/MSDK)"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_JOYSTICK_MODULE_TAKING_OFF as T_DjiReturnCode,
        description: "Not allowed to obtain/release joystick control authority when drone is taking off ",
        suggestion: Some("Please do it before or after taking off"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_JOYSTICK_MODULE_LANDING as T_DjiReturnCode,
        description: "Not allowed to obtain/release joystick control authority when drone is landing",
        suggestion: Some("Please do it before or after landing"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_JOYSTICK_MODULE_CMD_INVALID as T_DjiReturnCode,
        description: "Invalid input command",
        suggestion: Some("Please check your input command which only support 0/1"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_JOYSTICK_MODULE_RC_NOT_P_MODE as T_DjiReturnCode,
        description: "Not allowed to obtain/release joystick control authority when rc is not in P_MODE",
        suggestion: Some("Please switch RC to P_MODE"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_JOYSTICK_MODULE_CMD_LENGTH_ERROR
            as T_DjiReturnCode,
        description: "Invalid length of input command",
        suggestion: Some("Please input valid length command"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_JOYSTICK_MODULE_HAS_NO_JOYSTICK_AUTHORITY
            as T_DjiReturnCode,
        description: "Not allowed to release joystick control authority when drone has no joystick authority",
        suggestion: Some("Please obtain joystick authority first"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_JOYSTICK_MODULE_IN_RC_LOST_ACTION
            as T_DjiReturnCode,
        description: "Not allowed to obtain/release joystick control authority when drone is executing rc lost action",
        suggestion: Some("Please change battery"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ACTION_MODULE_TRIGGER_ERROR_MOTOR_ON
            as T_DjiReturnCode,
        description: "now motor is on",
        suggestion: Some("Please check motor status"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ACTION_MODULE_TRIGGER_ERROR_MOTOR_OFF
            as T_DjiReturnCode,
        description: "now motor is off",
        suggestion: Some("Please check motor status"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ACTION_MODULE_TRIGGER_ERROR_IN_AIR
            as T_DjiReturnCode,
        description: "aircraft is in air",
        suggestion: Some("Please check aircraft flight status"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ACTION_MODULE_TRIGGER_ERROR_NOT_IN_AIR
            as T_DjiReturnCode,
        description: "aircraft is not in air",
        suggestion: Some("Please check aircraft flight status"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ACTION_MODULE_TRIGGER_ERROR_HOME_POINT_NOT_SET
            as T_DjiReturnCode,
        description: "home point not set",
        suggestion: Some("Please set home point"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ACTION_MODULE_TRIGGER_ERROR_BAD_GPS
            as T_DjiReturnCode,
        description: "bad GPS",
        suggestion: Some("Please fly where the GPS signal is good"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ACTION_MODULE_TRIGGER_ERROR_IN_SIMULATION
            as T_DjiReturnCode,
        description: "in simulation",
        suggestion: Some("Please exit simulation first"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ACTION_MODULE_TRIGGER_ERROR_CANNOT_START_MOTOR
            as T_DjiReturnCode,
        description: "can not start motor",
        suggestion: Some("Please check motor status"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ACTION_MODULE_TRIGGER_ERROR_LOW_VOLTAGE
            as T_DjiReturnCode,
        description: "low voltage",
        suggestion: Some("Please change battery"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ACTION_MODULE_TRIGGER_ERROR_SPEED_TOO_LARGE
            as T_DjiReturnCode,
        description: "speed too large",
        suggestion: Some("Please slow down"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ARREST_FLYING_MODULE_REGISTER_LOGOUT_SET_SUCCESS
            as T_DjiReturnCode,
        description: "register/logout/execute arrest-flying success",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ARREST_FLYING_MODULE_REGISTER_LOGOUT_NULL_POINTER
            as T_DjiReturnCode,
        description: "null pointer when register/logout arrest-flying",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ARREST_FLYING_MODULE_HMS_CODE_HAS_REGISTED
            as T_DjiReturnCode,
        description: "duplicate hms code",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ARREST_FLYING_MODULE_HMS_CODE_NOT_FIND
            as T_DjiReturnCode,
        description: "invalid hms code",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ARREST_FLYING_MODULE_ADD_ITEM_NO_DECRIPTION
            as T_DjiReturnCode,
        description: "no description when register arrest-flying",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ARREST_FLYING_MODULE_REGISTER_ID_INVALID
            as T_DjiReturnCode,
        description: "invalid request id",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ARREST_FLYING_MODULE_STOP_IN_AIR_HMSCODE_NOT_IN_WHITE_TABLE
            as T_DjiReturnCode,
        description: "hms code is not in white list for allowing stop motor in the air",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ARREST_FLYING_MODULE_INVALID_FORMAT_HMSCODE
            as T_DjiReturnCode,
        description: "invalid hms code format",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_ARREST_FLYING_MODULE_HMSCODE_NOT_IN_WHITE_TABLE
            as T_DjiReturnCode,
        description: "hms code is not in arrest-flying white list",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_HOME_LOCATION_MODULE_UNKNOWN_FAILED_REASON
            as T_DjiReturnCode,
        description: "set home location fail, unknown reason",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_HOME_LOCATION_MODULE_INVALID_GPS_COORDINATE
            as T_DjiReturnCode,
        description: "invalid GPS coordinate when set APP or RC to be home location",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_HOME_LOCATION_MODULE_NOT_BE_RECORD
            as T_DjiReturnCode,
        description: "home location is not inited",
        suggestion: Some("Please waiting for aircraft recording home location"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_HOME_LOCATION_MODULE_GPS_NOT_READY
            as T_DjiReturnCode,
        description: "GPS level < 4",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_HOME_LOCATION_MODULE_DIS_TOO_FAR
            as T_DjiReturnCode,
        description: "new home location is more than 20km away from current home locaton(APP/RC)",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_EMERGENCY_STOP_MOTOR_MODULE_VERSION_NOT_MATCH
            as T_DjiReturnCode,
        description: "emergency stop motor version not match",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_FC_EMERGENCY_STOP_MOTOR_MODULE_CMD_INVALID
            as T_DjiReturnCode,
        description: "emergency stop motor cmd invalid",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_UNSUPPORTED_COMMAND
            as T_DjiReturnCode,
        description: "Command not supported",
        suggestion: Some("Check the firmware or command validity"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_TIMEOUT
            as T_DjiReturnCode,
        description: "Camera's execution of this action has timed out",
        suggestion: Some("Try again or check the firmware or command"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_RAM_ALLOCATION_FAILED
            as T_DjiReturnCode,
        description: "Camera's execution of this action is out of memory",
        suggestion: Some("Please contact <dev@dji.com> for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_INVALID_COMMAND_PARAMETER
            as T_DjiReturnCode,
        description: "Camera received invalid parameters",
        suggestion: Some("Check the validity of the parameter"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_UNSUPPORTED_COMMAND_IN_CUR_STATE
            as T_DjiReturnCode,
        description: "Camera is busy or the command is not supported in the Camera's current state",
        suggestion: Some("Check current camera state is if appropriate fot the CMD"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_CAMERA_TIME_NOT_SYNCHRONIZED
            as T_DjiReturnCode,
        description: "The time stamp of the camera is not sync",
        suggestion: Some("Please contact <dev@dji.com> for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_PARAMETER_SET_FAILED
            as T_DjiReturnCode,
        description: "Camera failed to set the parameters it received",
        suggestion: Some(
            "Please check the parameter to set is if supported in your devices.",
        ),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_PARAMETER_GET_FAILED
            as T_DjiReturnCode,
        description: "Camera param get failed",
        suggestion: Some(
            "Please check the parameter to get is if supported in your devices.",
        ),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_SD_CARD_MISSING
            as T_DjiReturnCode,
        description: "Camera has no SD Card",
        suggestion: Some("Please install SD card."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_SD_CARD_FULL
            as T_DjiReturnCode,
        description: "The Camera's SD Card is full",
        suggestion: Some("Please make sure the SD card has enough space."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_SD_CARD_ERROR
            as T_DjiReturnCode,
        description: "Error accessing the SD Card",
        suggestion: Some("Please check the validity of the SD card."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_SENSOR_ERROR
            as T_DjiReturnCode,
        description: "Camera sensor error",
        suggestion: Some("Please contact <dev@dji.com> for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_SYSTEM_ERROR
            as T_DjiReturnCode,
        description: "Camera system error",
        suggestion: Some(
            "Please recheck all the running conditions or contact <dev@dji.com> for help.",
        ),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_PARAMETER_TOTAL_TOO_LONG
            as T_DjiReturnCode,
        description: "Camera param get failed",
        suggestion: Some("Please check the validity of the parameter length"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_MODULE_INACTIVATED
            as T_DjiReturnCode,
        description: "Camera module is not activated",
        suggestion: Some("Please activate the module first."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_FIRMWARE_DATA_NUM_DISCONTINUOUS
            as T_DjiReturnCode,
        description: "The seq number of Firmware data is invalid",
        suggestion: Some("Please check the validity of the camera firmware."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_FIRMWARE_VERIFICATION_ERROR
            as T_DjiReturnCode,
        description: "Firmware check error",
        suggestion: Some("Please check the validity of the camera firmware."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_FLASH_WRITE_ERROR
            as T_DjiReturnCode,
        description: "Camera flash write error",
        suggestion: Some("Please contact <dev@dji.com> for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_FIRMWARE_TYPE_MISMATCH
            as T_DjiReturnCode,
        description: "Firmware type is invalid",
        suggestion: Some("Please check the validity of the camera firmware."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_REMOTE_CONTROL_UNCONNECTED
            as T_DjiReturnCode,
        description: "Remote Control is disconnected now",
        suggestion: Some("Please check the connection with remote control is if OK."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_HARDWARE_ERROR
            as T_DjiReturnCode,
        description: "Camera hardware error",
        suggestion: Some("Please contact <dev@dji.com> for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_AIRCRAFT_UNCONNECTED
            as T_DjiReturnCode,
        description: "Disconnect with aircraft",
        suggestion: Some("Please check the connection with aircraft is if OK."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_CANNOT_UPGRADE_IN_CUR_STATE
            as T_DjiReturnCode,
        description: "Camera cannot not upgrade in current status",
        suggestion: Some("Please contact <dev@dji.com> for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_CAMERA_MANAGER_MODULE_CODE_UNDEFINE_ERROR
            as T_DjiReturnCode,
        description: "Undefined error",
        suggestion: Some("Please contact <dev@dji.com> for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_UNSUPPORTED_COMMAND
            as T_DjiReturnCode,
        description: "Command not supported",
        suggestion: Some("Check the firmware or command validity"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_TIMEOUT
            as T_DjiReturnCode,
        description: "Camera's execution of this action has timed out",
        suggestion: Some("Try again or check the firmware or command"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_RAM_ALLOCATION_FAILED
            as T_DjiReturnCode,
        description: "Camera's execution of this action is out of memory",
        suggestion: Some("Please contact <dev@dji.com> for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_INVALID_COMMAND_PARAMETER
            as T_DjiReturnCode,
        description: "Camera received invalid parameters",
        suggestion: Some("Check the validity of the parameter"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_UNSUPPORTED_COMMAND_IN_CUR_STATE
            as T_DjiReturnCode,
        description: "Camera is busy or the command is not supported in the Camera's current state",
        suggestion: Some("Check current camera state is if appropriate fot the CMD"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_CAMERA_TIME_NOT_SYNCHRONIZED
            as T_DjiReturnCode,
        description: "The time stamp of the camera is not sync",
        suggestion: Some("Please contact <dev@dji.com> for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_PARAMETER_SET_FAILED
            as T_DjiReturnCode,
        description: "Camera failed to set the parameters it received",
        suggestion: Some(
            "Please check the parameter to set is if supported in your devices.",
        ),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_PARAMETER_GET_FAILED
            as T_DjiReturnCode,
        description: "Camera param get failed",
        suggestion: Some(
            "Please check the parameter to get is if supported in your devices.",
        ),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_SD_CARD_MISSING
            as T_DjiReturnCode,
        description: "Camera has no SD Card",
        suggestion: Some("Please install SD card."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_SD_CARD_FULL
            as T_DjiReturnCode,
        description: "The Camera's SD Card is full",
        suggestion: Some("Please make sure the SD card has enough space."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_SD_CARD_ERROR
            as T_DjiReturnCode,
        description: "Error accessing the SD Card",
        suggestion: Some("Please check the validity of the SD card."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_SENSOR_ERROR
            as T_DjiReturnCode,
        description: "Camera sensor error",
        suggestion: Some("Please contact <dev@dji.com> for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_SYSTEM_ERROR
            as T_DjiReturnCode,
        description: "Camera system error",
        suggestion: Some(
            "Please recheck all the running conditions or contact <dev@dji.com> for help.",
        ),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_PARAMETER_TOTAL_TOO_LONG
            as T_DjiReturnCode,
        description: "Camera param get failed",
        suggestion: Some("Please check the validity of the parameter length"),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_MODULE_INACTIVATED
            as T_DjiReturnCode,
        description: "Camera module is not activated",
        suggestion: Some("Please activate the module first."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_FIRMWARE_DATA_NUM_DISCONTINUOUS
            as T_DjiReturnCode,
        description: "The seq number of Firmware data is invalid",
        suggestion: Some("Please check the validity of the camera firmware."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_FIRMWARE_VERIFICATION_ERROR
            as T_DjiReturnCode,
        description: "Firmware check error",
        suggestion: Some("Please check the validity of the camera firmware."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_FLASH_WRITE_ERROR
            as T_DjiReturnCode,
        description: "Camera flash write error",
        suggestion: Some("Please contact <dev@dji.com> for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_FIRMWARE_TYPE_MISMATCH
            as T_DjiReturnCode,
        description: "Firmware type is invalid",
        suggestion: Some("Please check the validity of the camera firmware."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_REMOTE_CONTROL_UNCONNECTED
            as T_DjiReturnCode,
        description: "Remote Control is disconnected now",
        suggestion: Some("Please check the connection with remote control is if OK."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_HARDWARE_ERROR
            as T_DjiReturnCode,
        description: "Camera hardware error",
        suggestion: Some("Please contact <dev@dji.com> for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_AIRCRAFT_UNCONNECTED
            as T_DjiReturnCode,
        description: "Disconnect with aircraft",
        suggestion: Some("Please check the connection with aircraft is if OK."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_CANNOT_UPGRADE_IN_CUR_STATE
            as T_DjiReturnCode,
        description: "Camera cannot not upgrade in current status",
        suggestion: Some("Please contact <dev@dji.com> for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_GIMBAL_MANAGER_MODULE_CODE_UNDEFINE_ERROR
            as T_DjiReturnCode,
        description: "Undefined error",
        suggestion: Some("Please contact <dev@dji.com> for help."),
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_COMMON_SUCCESS
            as T_DjiReturnCode,
        description: "Execute waypoint v2 cmd successfully",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_COMMON_INVALID_DATA_LENGTH
            as T_DjiReturnCode,
        description: "The length of the data is illegal based on the protocol ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_COMMON_INVALD_FLOAT_NUM
            as T_DjiReturnCode,
        description: "Invalid float number (NAN or INF) ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_WP_VERSION_NO_MATCH
            as T_DjiReturnCode,
        description: "Waypoint mission version can't match with firmware ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_COMMON_UNKNOWN
            as T_DjiReturnCode,
        description: "Fatal error\t Unexpected result\t ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_RESV
            as T_DjiReturnCode,
        description: "Reserved",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_INIT_WP_NUM_TOO_MANY
            as T_DjiReturnCode,
        description: "Min_initial_waypoint_num is large than permitted_max_waypoint_num ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_INIT_WP_NUM_TOO_FEW
            as T_DjiReturnCode,
        description: "Min_initial_waypoint_num is less than permitted_min_waypoint_num ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_INIT_INVALID_END_INDEX
            as T_DjiReturnCode,
        description: "Waypoint_end_index is equal or large than total_waypoint_num ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_UPLOAD_START_ID_GT_END_ID
            as T_DjiReturnCode,
        description: "The start index is greater than end index of upload wps ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_UPLOAD_END_ID_GT_TOTAL_NUM
            as T_DjiReturnCode,
        description: "The end index of uplod wps is greater than inited total numbers ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_DOWNLOAD_WPS_NOT_IN_STORED_RAGNE
            as T_DjiReturnCode,
        description: "The index of first and end waypoint expected to download is not in range of stored in FC ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_CUR_POS_IS_FAR_AWAY_FROM_FIRST_WP
            as T_DjiReturnCode,
        description: "Current position is far away from the first waypoint. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_ADJ_WPS_TOO_CLOSE
            as T_DjiReturnCode,
        description: "It is too close from two adjacent waypoints",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_ADJ_WPS_TOO_FAR
            as T_DjiReturnCode,
        description: "The distance betwween two adjacent waypoints is not in[0.5m, 5000m]",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_UPLOAD_MAX_VEL_GT_GLOBAL
            as T_DjiReturnCode,
        description: "The max vel of uplod wp is greater than global max vel ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_UPLOAD_LOCAL_CRUISE_VEL_GT_LOCAL_MAX
            as T_DjiReturnCode,
        description: "The local cruise vel of upload wp is greater than local max vel ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_UPLOAD_LOCAL_CRUISE_VEL_GT_GLOBAL_MAX
            as T_DjiReturnCode,
        description: "The local cruise vel of upload wp is greater than global max vel ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_INIT_INVALID_GLOBAL_MAX_VEL
            as T_DjiReturnCode,
        description: "Global_max_vel is greater than permitted_max_vel or less than permitted_min_vel ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_GLOBAL_CRUISE_VEL_GT_MAX_VEL
            as T_DjiReturnCode,
        description: "Global_cruise_vel is greater than global_max_vel ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_INIT_INVALID_GOTO_FIRST_FLAG
            as T_DjiReturnCode,
        description: "Goto_first_point_mode is out of range of waypoint_goto_first_flag_t_enum ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_INIT_INVALID_FINISHED_ACTION
            as T_DjiReturnCode,
        description: "Finished_action is out of range of wp_plan_finish_action_t_enum ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_INIT_INVALID_RC_LOST_ACTION
            as T_DjiReturnCode,
        description: "Rc_lost_action is out of range of wp_plan_rc_lost_action_t_enum ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_UPLOAD_YAW_MODE_INVALID
            as T_DjiReturnCode,
        description: "The yaw mode of upload wp is invalid. reference to waypoint2_yaw_mode_t defined in math_waypoint_planner.h ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_UPLOAD_YAW_CMD_NOT_IN_RANGE
            as T_DjiReturnCode,
        description: "The yaw command of upload wp is not in range. the range for MR:[-180 180]",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_UPLOAD_YAW_TURN_DIRECTION_INVALID
            as T_DjiReturnCode,
        description: "The yaw turn direction of upload wp is invalid. it should be 0:clockwise or 1:anti-clockwise ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_UPLOAD_WP_TYPE_INVALID
            as T_DjiReturnCode,
        description: "The wp type of upload wp is invalid. reference to waypoint_type_t defined in math_waypoint_planner.h ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_GO_STOP_CMD_INVALID
            as T_DjiReturnCode,
        description: "Go/stop command is invalid. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_INVALID_PAUSE_RECOVERY_CMD
            as T_DjiReturnCode,
        description: "The command of pause/recovery is not equal to any of the command enum ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_INVALID_BREAK_RESTORE_CMD
            as T_DjiReturnCode,
        description: "The command of break/restore is not equal to any of the command enum ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_INIT_INVALID_REF_POINT
            as T_DjiReturnCode,
        description: "Initial reference point position coordinate exceed set range ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_DAMPING_DIS_GE_DIS_OF_ADJ_POINTS
            as T_DjiReturnCode,
        description: "The damping dis is greater than or equal the distance of adjacent point ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_UPLOAD_CANNT_SET_WP_LINE_EXIT_TYPE
            as T_DjiReturnCode,
        description: "Cann't set wp_line_exit type to wp ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_INIT_INFO_NOT_UPLOADED
            as T_DjiReturnCode,
        description: "The init info of Ground Station is not uploaded yet ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_WP_HAS_NOT_UPLOADED
            as T_DjiReturnCode,
        description: "The wp has not uploaded yet ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_UPLOADED_WP_NOT_ENOUGH
            as T_DjiReturnCode,
        description: "Min_initial_waypoint_num is not uploaded. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_GS_HAS_STARTED
            as T_DjiReturnCode,
        description: "Waypoint plan has started when received go command. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_GS_NOT_RUNNING
            as T_DjiReturnCode,
        description: "Waypoint plan not running when received stop command. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_GS_NOT_RUNNING_FOR_PAUSE_RECOVERY
            as T_DjiReturnCode,
        description: "Ground station(GS) is not started(used by pause/recovery) ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_GS_NOT_RUNNING_FOR_BREAK_RESTORE
            as T_DjiReturnCode,
        description: "Ground station(GS) is not started(used by break/restore) ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_NOT_IN_WP_MIS
            as T_DjiReturnCode,
        description: "Not in the waypoint mission(MIS)(cannot pause/recovery or break/restore) ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_MIS_HAS_BEEN_PAUSED
            as T_DjiReturnCode,
        description: "The current status is paused",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_MIS_NOT_PAUSED
            as T_DjiReturnCode,
        description: "Not in paused status",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_MIS_HAS_BEEN_BROKEN
            as T_DjiReturnCode,
        description: "The current status is broken",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_MIS_NOT_BROKEN
            as T_DjiReturnCode,
        description: "Not in break status",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_PAUSE_RECOVERY_NOT_SUPPORTED
            as T_DjiReturnCode,
        description: "The configuration forbid using pause/recovery API ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_BREAK_RESTORE_NOT_SUPPORTED
            as T_DjiReturnCode,
        description: "The configuration forbid using break/restore API ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_NO_BREAK_POINT
            as T_DjiReturnCode,
        description: "No break point is recorded for restore ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_NO_CUR_TRAJ_PROJECT
            as T_DjiReturnCode,
        description: "No current trajectory project point is recorded for restore ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_NO_NXT_TRAJ_PROJECT
            as T_DjiReturnCode,
        description: "No next trajectory project point is recorded for restore ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_NO_NNT_TRAJ_PROJECT
            as T_DjiReturnCode,
        description: "No next the next trajectory project point is recorded for restore ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_UPLOAD_WP_ID_NOT_CONTINUE
            as T_DjiReturnCode,
        description: "The index of upload wp is not continue after the store wp ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_WP_LINE_ENTER_NOT_SET_TO_START_WP
            as T_DjiReturnCode,
        description: "The WP_LINE_ENTER wp_type set to a wp which is not the init start waypoint ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_INIT_WP_WHEN_PLAN_HAS_STARTED
            as T_DjiReturnCode,
        description: "The waypoint plan has started when initializing waypoint ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_DAMPING_DIS_EXCEED_RANGE
            as T_DjiReturnCode,
        description: "Waypoint damping distance exceed set range ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_WAYPOINT_COOR_EXCEED_RANGE
            as T_DjiReturnCode,
        description: "Waypoint position coordinate exceed rational range ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_FIRST_WP_TYPE_IS_WP_TURN_NO
            as T_DjiReturnCode,
        description: "First waypoint type error",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_WP_EXCEED_RADIUS_LIMIT
            as T_DjiReturnCode,
        description: "Waypoint position exceed radius limit ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRAJ_WP_EXCEED_HEIGHT_LIMIT
            as T_DjiReturnCode,
        description: "Waypoint position exceed height limit ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_STATUS_RESV
            as T_DjiReturnCode,
        description: "Reserved error code",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_STATUS_WP_MIS_CHECK_FAIL
            as T_DjiReturnCode,
        description: "Head_node is null or atti_not_healthy or gyro_not_healthy or horiz_vel_not healthy or horiz_abs_pos_not_healthy. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_STATUS_HOME_NOT_RECORDED
            as T_DjiReturnCode,
        description: "The home point is no recorded yet\t which will be executed at the first time of GPS level > 3(MR\tFW). ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_STATUS_LOW_LOCATION_ACCURACY
            as T_DjiReturnCode,
        description: "Current location accuracy is low for bad GPS signal. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_STATUS_RTK_CONDITION_IS_NOT_READY
            as T_DjiReturnCode,
        description: "Use rtk_data\t but rtk is not connected or rtk_data is invalid ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_SECURE_RESV
            as T_DjiReturnCode,
        description: "Reserved error code",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_SECURE_CROSS_NFZ
            as T_DjiReturnCode,
        description: "The trajectory cross the NFZ ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_SECURE_BAT_LOW
            as T_DjiReturnCode,
        description: "Current capacity of smart battery or voltage of non-smart battery is lower than level 1 or level 2 threshold ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTION_COMMON_RESV
            as T_DjiReturnCode,
        description: "Reserved error code",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTION_COMMON_ACTION_ID_DUPLICATED
            as T_DjiReturnCode,
        description: "The ID of Action is duplicated. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTION_COMMON_ACTION_ITEMS_SPACE_NOT_ENOUGH
            as T_DjiReturnCode,
        description: "There is no enough memory space for new Action Item ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTION_COMMON_ACTION_SIZE_GT_BUF_SIZE
            as T_DjiReturnCode,
        description: "The size of buffer used to get the info of Action is less than the size of Action. Normally users can not get this. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTION_COMMON_ACTION_ID_NOT_FOUND
            as T_DjiReturnCode,
        description: "The ID of Action is not found. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTION_COMMON_DOWNLOAD_ACTION_ID_RANGE_ERROR
            as T_DjiReturnCode,
        description: "The download action start id is bigger than the action end id ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTION_COMMON_NO_ACTION_ITEMS_STORED
            as T_DjiReturnCode,
        description: "Can not download or get min-max action ID for no action items stored in action kernel ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRIGGER_RESV
            as T_DjiReturnCode,
        description: "Reserved error code",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRIGGER_TYPE_INVALID
            as T_DjiReturnCode,
        description: "The type ID of Trigger is invalid. It might not defined or the information is empty. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRIGGER_REACH_WP_END_INDEX_LT_START_INDEX
            as T_DjiReturnCode,
        description: "Wp_end_index is less than wp_start_index in reach_waypoint_trigger. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRIGGER_REACH_WP_INVALID_INTERVAL_WP_NUM
            as T_DjiReturnCode,
        description: "Interval_wp_num is large than the difference of wp_start_index and wp_end_index in reach_waypoint_trigger. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRIGGER_REACH_WP_INVALID_AUTO_TERMINATE_WP_NUM
            as T_DjiReturnCode,
        description: "Auto_terminate_wp_num is large than interval_wp_num in reach_waypoint_trigger. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRIGGER_ASSOCIATE_INVALID_TYPE
            as T_DjiReturnCode,
        description: "The associate_type is greater than the maximum value. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_TRIGGER_SIMPLE_INTERVAL_INVALID_TYPE
            as T_DjiReturnCode,
        description: "The interval type is greater than the maximum value. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_COMMON_RESV
            as T_DjiReturnCode,
        description: "Reserved error code",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_COMMON_ACTUATOR_EXEC_NON_SUPPORTED
            as T_DjiReturnCode,
        description: "The execution of Actuator is not supported\t e.g.\t try to stop camera shooting. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_COMMON_ACTUATOR_TYPE_INVALID
            as T_DjiReturnCode,
        description: "The type ID of Actuator is invalid. It might not defined or the information is empty. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_COMMON_ACTUATOR_FUNC_INVALID
            as T_DjiReturnCode,
        description: "The Function ID of Actuator is invalid. It might not defined or the information is empty. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_CAMERA_RESV
            as T_DjiReturnCode,
        description: "Reserved error code",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_CAMERA_SEND_SINGLE_SHOT_CMD_TO_CAMERA_FAIL
            as T_DjiReturnCode,
        description: "Fail to send shot cmd to camera for no camera or camera is busy. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_CAMERA_SEND_VIDEO_START_CMD_TO_CAMERA_FAIL
            as T_DjiReturnCode,
        description: "Fail to send video start cmd to camera for no camera or camera is busy. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_CAMERA_SEND_VIDEO_STOP_CMD_TO_CAMERA_FAIL
            as T_DjiReturnCode,
        description: "Fail to send video stop cmd to camera for no camera or camera is not busy. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_CAMERA_FOCUS_PARAM_XY_INVALID
            as T_DjiReturnCode,
        description: "Camera focus param xy exceed valid range (0\t 1). ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_CAMERA_SEND_FOCUS_CMD_TO_CAMERA_FAIL
            as T_DjiReturnCode,
        description: "Fail to send focus cmd to camera for no camera or camera is busy. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_CAMERA_SEND_FOCALIZE_CMD_TO_CAMERA_FAIL
            as T_DjiReturnCode,
        description: "Fail to send focalize cmd to camera for no camera or camera is busy. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_CAMERA_FOCAL_DISTANCE_INVALID
            as T_DjiReturnCode,
        description: "Focal distance of camera focalize function exceed valid range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_CAMERA_EXEC_FAIL
            as T_DjiReturnCode,
        description: "This err code indicate camera fail to exec coressponding cmd\t and the low 8 bit",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_GIMBAL_RESV
            as T_DjiReturnCode,
        description: "Reserved error code",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_GIMBAL_INVALID_RPY_ANGLE_CTRL_CMD
            as T_DjiReturnCode,
        description: "Gimbal roll\tpitch yaw angle ctrl cmd param invalid\t",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_GIMBAL_INVALID_DURATION_CMD
            as T_DjiReturnCode,
        description: "Gimbal duration param invalid\t unable to exec. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_GIMBAL_FAIL_TO_ARRIVE_TGT_ANGLE
            as T_DjiReturnCode,
        description: "Gimbal fail to arrive target angle . ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_GIMBAL_FAIL_TO_SEND_CMD_TO_GIMBAL
            as T_DjiReturnCode,
        description: "Fail to send cmd to gimbal for gimbal is busy or no gimbal. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_GIMBAL_THIS_INDEX_OF_GIMBAL_NOT_DOING_UNIFORM_CTRL
            as T_DjiReturnCode,
        description: "Fail to stop gimbal uniform ctrl because index error. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_FLIGHT_RESV
            as T_DjiReturnCode,
        description: "Reserved error code",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_FLIGHT_YAW_INVALID_YAW_ANGLE
            as T_DjiReturnCode,
        description: "Yaw angle is lager max yaw angle. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_FLIGHT_YAW_TO_TGT_ANGLE_TIMEOUT
            as T_DjiReturnCode,
        description: "Failed to target yaw angle because of timeout. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_FLIGHT_ACTION_YAW_OCCUPIED
            as T_DjiReturnCode,
        description: "Failed to target yaw angle because of timeout. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_FLIGHT_CUR_AND_TGT_VEL_CLE_STATUE_EQUAL
            as T_DjiReturnCode,
        description: "Failed to current and target vel not equal. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_PAYLOAD_RESV
            as T_DjiReturnCode,
        description: "Failed to payload reserved error code. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_PAYLOAD_FAIL_TO_SEND_CMD_TO_PAYLOAD
            as T_DjiReturnCode,
        description: "Failed to sned cmd to payload. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V2_MODULE_CODE_ACTUATOR_PAYLOAD_EXEC_FAILED
            as T_DjiReturnCode,
        description: "Failed to execute payload actuator. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_COMMON_SUCCESS
            as T_DjiReturnCode,
        description: "Execute waypoint v3 cmd successfully. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_MISSION_ID_NOT_EXIST
            as T_DjiReturnCode,
        description: "Execute waypoint v3 mission id not match. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_WAYLINE_INFO_ERROR
            as T_DjiReturnCode,
        description: "Execute waypoint v3 wayline info error. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_WPMZ_FILE_VERSION_NOT_MATCH
            as T_DjiReturnCode,
        description: "Execute waypoint v3 wpmz file not match. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_WPMZ_FILE_LOAD_ERROR
            as T_DjiReturnCode,
        description: "Load waypoint v3 wpmz file error. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_NO_BREAK_INFO
            as T_DjiReturnCode,
        description: "Execute waypoint v3 no break info error. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_CMD_INVALID
            as T_DjiReturnCode,
        description: "Execute waypoint v3 cmd invalid. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_CANNOT_START_WAYLINE_WHEN_WAYLINE_RUNNING
            as T_DjiReturnCode,
        description: "Cannot start wayline when wayline running. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_CANNOT_BREAK_WAYLINE_IN_CUR_STATE
            as T_DjiReturnCode,
        description: "Cannot break wayline in current state. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_CANNOT_STOP_WAYLINE_WHEN_WAYLINE_NOT_RUNNING
            as T_DjiReturnCode,
        description: "Cannot stop wayline when wayline not running. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_CANNOT_BREAK_WAYLINE_WHEN_WAYLINE_NOT_RUNNING
            as T_DjiReturnCode,
        description: "Cannot break wayline when wayline not running. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_CANNOT_REQUEST_DRONE_CONTROL
            as T_DjiReturnCode,
        description: "Flight mission conflict, unable to obtain control auth of the aircraft. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_CANNOT_RESUME_WAYLINE_IN_CUR_STATE
            as T_DjiReturnCode,
        description: "Failed to resume wayline in current state. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_HEIGHT_LIMIT
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to height limit. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_RADIUS_LIMIT
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to radius limit. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_CROSS_FLYLIMIT_AERA
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to cross flylimit area. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_LOW_LIMIT
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to low limit. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_OBSTACAL_STOP
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to obstacal stop. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_RTK_DISCONNECT
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to rtk disconnect. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_BOUNDARY_LIMIT
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to boundary limit. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_RC_PITCH_ROLL_BREAK
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to rc pitch roll break. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_AIRPORT_HEIGHT_LIMIT
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to airport height limit. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_REQUEST_TAKEOFF_FAIL
            as T_DjiReturnCode,
        description: "Failed to request take off. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_AUTOTAKEOFF_RUN_FAIL
            as T_DjiReturnCode,
        description: "Failed to run auto take off. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_REQUEST_WAYLINE_FAIL
            as T_DjiReturnCode,
        description: "Failed to request wayline. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_AGRO_PLAN_FAIL
            as T_DjiReturnCode,
        description: "Failed to agro plan. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_REQUEST_QUICK_TAKEOFF_ASSIST_FAIL
            as T_DjiReturnCode,
        description: "Failed to request quick take off assist. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_QUICK_TAKEOFF_ASSIST_RUN_FAIL
            as T_DjiReturnCode,
        description: "Failed to run quick takeoff assist. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_VFENCE_LIMIT
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to vfence limit. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_GPS_INVALID
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to gps invalid. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_CANNOT_START_AT_CURRENT_RC_MODE
            as T_DjiReturnCode,
        description: "Failed to start at current rc mode. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_HOME_POINT_NOT_RECORDED
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to homepoint not recorded. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_LOWER_BATTERY
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to lower battery. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_RETURN_HOME
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to return home. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ADSB_ERROR
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to adsb error. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_RC_LOST as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to rc lost. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_RTK_NOT_READY
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to rtk not ready. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_DRONE_IS_MOVING
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to drone is moving. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_DRONE_ON_GROUND_MOTOR_ON
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to drone on ground motor on. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_SURFACE_FOLLOW_CAMERA_INVALID
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to surface follow camera invalid. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_SURFACE_FOLLOW_HEIGHT_INVALID
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to surface follow height invalid.",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_SURFACE_FOLLOW_MAP_WRONG
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to surface follow map wrong. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_HOMEPOINT_NOT_MATCH_RTK
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to homepoint not match rtk. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_STRONG_WIND_GOHOME
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to strong wind gohome. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_DRONE_CRITICAL_ERROR
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to drone critical error. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_CANNOT_FIND_PAYLOAD
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to cannot find payload. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_EXECUTION_FAILED
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action execution failed. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_FARM_NO_PESTICIDE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to farm no pesticide. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_RADAR_DISCONNECT
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to radar disconnect. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_USER_EXIT
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to user exit. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_USER_BREAK
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to user break. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_USER_SET_GOHOME
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to user set gohome. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_USER_AGRO_PLANNER_STATE_CHANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to user agro panner state change. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_USER_SWITCH_RC_MODE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to user switch rc mode. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_INIT_FAIL
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj init failed. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_JOB_EXIT_BUT_MIS_RUNNING
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj job exit but mis running. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_ON_GROUND_MOTOR_ON_CANNOT_GO
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj on ground motor is turn on. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_INVALID_START_INDEX_OR_PROG
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj invalid start index. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_INVALID_CSYS_MODE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj invalid csys mode. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_INVALID_HEIGHT_MODE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj invalid height mode. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_INVALID_FLY_WP_MODE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj invalid fly wp mode. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_INVALID_YAW_MODE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj invalid yaw mode. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_INVALID_TURN_DIR_MODE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj invalid turn dir mode. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_INVALID_WP_TYPE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj invalid wp type. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_FIR_LAS_WP_TYPE_ERROR
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to fir las wp type error. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_GLOB_VEL_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj wp global vel out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_WP_NUM_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj wp num out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_LAT_LONG_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj lat or lon out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_DAMP_DIS_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj damp dis out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_MAX_VEL_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj max vel out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_VEL_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj vel out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_WP_YAW_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj wp yaw out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_INVALID_YAW_MODE_IN_VERT_SEGM
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj invalid yaw mode in vert segm. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_WP_BREAK_INFO_MISSION_ID_CHANGED
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj wp break info mission id changed. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_WP_BREAK_INFO_PROGRESS_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj wp break info progress out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_WP_BREAK_INFO_INVALID_MISSION_STATE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj wp break info invalid mission state. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_WP_BREAK_INFO_WP_INDEX_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj wp break info wp index out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_BREAK_LAT_LONG_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj break lat or lon out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_BREAK_INFO_WP_YAW_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj break info wp yaw out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_INVALID_BREAK_INFO_FLAG
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj invalid break info flag. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_GET_TRAJ_INFO_FAILED
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj get info failed. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_GENERATE_FAIL
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj generate failed. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_LIB_RUN_FAIL
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj lib run failed. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRAJ_LIB_EMERGENCY_BRAKE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to traj lib emergency brake. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_NOT_FOUND
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action not found. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_INDEX_REPEATED
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action index repeated. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_INFO_SIZE_TOO_LONG_OR_TOO_SHORT
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to size too long or too short. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_TREE_EMPTY
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action tree empty. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_TREE_LAYER_EMPTY
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action tree layer empty. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_ID_REPEATED
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action repeated. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_NODE_CHILDREN_NUM_LT_2
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action mode children num less than 2. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_INDEX_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action index out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_ID_IS_65535
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action id is 65535. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_NODE_CHILDNUM_SUM_NOT_EQ_NEXT_LAYER_SIZE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action node child sum not equal next layer size. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_TREE_LAYER_NUM_TOO_MORE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action tree layer num too more. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_TREE_LAYER_NUM_TOO_LESS
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action tree layer num too less. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_GROUP_NUM_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action group num out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_GROUP_VALID_RANGE_ERROR
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action group valid range error. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_TREE_ROOT_STATUS_INVALID
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action tree root status invalid. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_TREE_NODE_STATUS_INVALID
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action tree mode status invalid. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_BREAK_INFO_ACTION_GROUP_ID_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to break info action group id out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_STATUS_TREE_SIZE_ERROR
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action status tree size error. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_BREAK_INFO_TRIGGER_RUN_RESULT_INVALID
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to break info trigger run result invalid. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_BREAK_INFO_ACTION_GROUP_ID_REPEATED
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to break info action group id repeated. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_BREAK_INFO_ACTION_LOCATION_REPEATED
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to break info action location repeated. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_BREAK_INFO_ACTION_LOCATION_OUT_OF_RANGE
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to break info action location out of range. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_RESUME_ID_NOT_IN_BREAK_INFO
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to resume id not in break info. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_RESUME_INFO_MODIFY_ACTION_STATUS_FROM_NO_INTERRUPT_TO_INTERRUPT
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to modify action status from no interrupt to interrupt. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTION_COMMON_ACTION_RESUME_FAIL_FOR_INVALID_RESUME_INFO
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to action resume failed for invalid resume info. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_ACTUATOR_COMMON_ACTUATOR_NOT_FOUND
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to actuator not found. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRIGGER_NOT_FOUND
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to trigger not found. ",
        suggestion: None,
    },
    ErrorObject {
        code: DjiErrorCode_DJI_ERROR_WAYPOINT_V3_MODULE_CODE_TRIGGER_SINGLE_TIME_CHECK_FAIL
            as T_DjiReturnCode,
        description: "Execute waypoint v3 failed due to single time check failed. ",
        suggestion: None,
    },
];
