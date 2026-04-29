pub mod app_match;
pub mod config;
pub mod doctor;
pub mod output;
pub mod policy;
pub mod protocol;

pub use app_match::{AppTargetSpec, match_app};
pub use config::{ComputerUseConfig, ConfigError};
pub use doctor::{DoctorCheck, DoctorReport, DoctorStatus, run_doctor};
pub use output::{AppSuggestion, ErrorBody, ErrorCode, StandardResponse};
pub use policy::{ActionCategory, ApprovalScope, MouseButton, ScrollDirection};
pub use protocol::{
    ActionResult, AppInfo, ClickRequest, DaemonRequest, DragRequest, ElementInfo, ElementLocator,
    Frame, GetAttr, HelperRequest, HelperResponse, IsState, KeyPhase, MouseAction,
    PermissionStatus, Point, RefId, RpcRequest, RpcResponse, ScreenshotAnnotation, ScreenshotInfo,
    ScreenshotRequest, ScrollRequest, Snapshot, SnapshotRequest, TargetSpec, WindowInfo,
};
