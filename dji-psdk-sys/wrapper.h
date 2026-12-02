/* Entry point for bindgen: every public PSDK header that should get Rust bindings.
 * Guarded with __has_include because older PSDK versions lack some headers.
 * After an SDK upgrade, refresh with: find Payload-SDK/psdk_lib/include -name "dji_*.h" */

#if __has_include("dji_aircraft_info.h")
#include "dji_aircraft_info.h"
#endif
#if __has_include("dji_camera_manager.h")
#include "dji_camera_manager.h"
#endif
#if __has_include("dji_cloud_api_by_websockt.h")
#include "dji_cloud_api_by_websockt.h"
#endif
#if __has_include("dji_core.h")
#include "dji_core.h"
#endif
#if __has_include("dji_error.h")
#include "dji_error.h"
#endif
#if __has_include("dji_fc_subscription.h")
#include "dji_fc_subscription.h"
#endif
#if __has_include("dji_flight_controller.h")
#include "dji_flight_controller.h"
#endif
#if __has_include("dji_fts.h")
#include "dji_fts.h"
#endif
#if __has_include("dji_gimbal.h")
#include "dji_gimbal.h"
#endif
#if __has_include("dji_gimbal_manager.h")
#include "dji_gimbal_manager.h"
#endif
#if __has_include("dji_high_speed_data_channel.h")
#include "dji_high_speed_data_channel.h"
#endif
#if __has_include("dji_hms_customization.h")
#include "dji_hms_customization.h"
#endif
#if __has_include("dji_hms.h")
#include "dji_hms.h"
#endif
#if __has_include("dji_hms_info_table.h")
#include "dji_hms_info_table.h"
#endif
#if __has_include("dji_hms_manager.h")
#include "dji_hms_manager.h"
#endif
#if __has_include("dji_interest_point.h")
#include "dji_interest_point.h"
#endif
#if __has_include("dji_liveview.h")
#include "dji_liveview.h"
#endif
#if __has_include("dji_logger.h")
#include "dji_logger.h"
#endif
#if __has_include("dji_low_speed_data_channel.h")
#include "dji_low_speed_data_channel.h"
#endif
#if __has_include("dji_mop_channel.h")
#include "dji_mop_channel.h"
#endif
#if __has_include("dji_network_rtk.h")
#include "dji_network_rtk.h"
#endif
#if __has_include("dji_open_ar.h")
#include "dji_open_ar.h"
#endif
#if __has_include("dji_payload_camera.h")
#include "dji_payload_camera.h"
#endif
#if __has_include("dji_perception.h")
#include "dji_perception.h"
#endif
#if __has_include("dji_platform.h")
#include "dji_platform.h"
#endif
#if __has_include("dji_positioning.h")
#include "dji_positioning.h"
#endif
#if __has_include("dji_power_management.h")
#include "dji_power_management.h"
#endif
#if __has_include("dji_psdk_hoist_controller.h")
#include "dji_psdk_hoist_controller.h"
#endif
#if __has_include("dji_sei_parser.h")
#include "dji_sei_parser.h"
#endif
#if __has_include("dji_tethered_battery.h")
#include "dji_tethered_battery.h"
#endif
#if __has_include("dji_time_sync.h")
#include "dji_time_sync.h"
#endif
#if __has_include("dji_typedef.h")
#include "dji_typedef.h"
#endif
#if __has_include("dji_upgrade.h")
#include "dji_upgrade.h"
#endif
#if __has_include("dji_version.h")
#include "dji_version.h"
#endif
#if __has_include("dji_waypoint_v2.h")
#include "dji_waypoint_v2.h"
#endif
#if __has_include("dji_waypoint_v2_type.h")
#include "dji_waypoint_v2_type.h"
#endif
#if __has_include("dji_waypoint_v3.h")
#include "dji_waypoint_v3.h"
#endif
#if __has_include("dji_widget.h")
#include "dji_widget.h"
#endif
#if __has_include("dji_widget_manager.h")
#include "dji_widget_manager.h"
#endif
#if __has_include("dji_xport.h")
#include "dji_xport.h"
#endif
