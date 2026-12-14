//! Go2 运动模式切换器。协议实现在 service 内跨机型共用，这里只提供型号路径。

pub use crate::robot::service::motion_switcher::API_IDS;
pub use crate::robot::service::motion_switcher::API_VERSION;
pub use crate::robot::service::motion_switcher::MOTION_SWITCHER_API_ID_CHECK_MODE;
pub use crate::robot::service::motion_switcher::MOTION_SWITCHER_API_ID_GET_SILENT;
pub use crate::robot::service::motion_switcher::MOTION_SWITCHER_API_ID_RELEASE_MODE;
pub use crate::robot::service::motion_switcher::MOTION_SWITCHER_API_ID_SELECT_MODE;
pub use crate::robot::service::motion_switcher::MOTION_SWITCHER_API_ID_SET_SILENT;
pub use crate::robot::service::motion_switcher::Mode;
pub use crate::robot::service::motion_switcher::MotionSwitcherClient;
pub use crate::robot::service::motion_switcher::SERVICE_NAME;
pub use crate::robot::service::motion_switcher::UT_SWITCH_ERR_BUSY;
pub use crate::robot::service::motion_switcher::UT_SWITCH_ERR_CMD;
pub use crate::robot::service::motion_switcher::UT_SWITCH_ERR_CUSTOMIZE;
pub use crate::robot::service::motion_switcher::UT_SWITCH_ERR_EVENT;
pub use crate::robot::service::motion_switcher::UT_SWITCH_ERR_EXEC_CHECK;
pub use crate::robot::service::motion_switcher::UT_SWITCH_ERR_EXEC_RELEASE;
pub use crate::robot::service::motion_switcher::UT_SWITCH_ERR_EXEC_SELECT;
pub use crate::robot::service::motion_switcher::UT_SWITCH_ERR_NAME;
pub use crate::robot::service::motion_switcher::UT_SWITCH_ERR_PARAMETR;
