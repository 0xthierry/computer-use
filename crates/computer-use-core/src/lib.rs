pub mod config;
pub mod doctor;
pub mod output;
pub mod policy;
pub mod protocol;

pub use config::{ComputerUseConfig, ConfigError};
pub use doctor::{DoctorCheck, DoctorReport, DoctorStatus, run_doctor};
pub use output::{ErrorBody, ErrorCode, StandardResponse};
pub use policy::{ActionCategory, ApprovalScope, MouseButton, ScrollDirection};
pub use protocol::{AppInfo, Frame, HelperRequest, HelperResponse, RefId, Snapshot, WindowInfo};
