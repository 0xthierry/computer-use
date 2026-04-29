use serde::{Deserialize, Serialize};

use crate::app_match::AppTargetSpec;
use crate::output::ErrorBody;
use crate::policy::{ApprovalScope, MouseButton, ScrollDirection};

use super::actions::{GetAttr, IsState, KeyPhase, MouseAction};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RpcRequest {
    pub id: u64,
    pub session: String,
    pub request: DaemonRequest,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RpcResponse {
    pub id: u64,
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorBody>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "method", content = "params", rename_all = "snake_case")]
pub enum DaemonRequest {
    Apps,
    Open {
        target: AppTargetSpec,
    },
    Activate {
        target: AppTargetSpec,
    },
    Snapshot(SnapshotRequest),
    Screenshot(ScreenshotRequest),
    Click(ClickRequest),
    Focus {
        target: String,
    },
    SetValue {
        target: String,
        value: String,
    },
    TypeText {
        target: Option<String>,
        text: String,
    },
    PressKey {
        key: String,
        phase: KeyPhase,
    },
    Scroll(ScrollRequest),
    ScrollIntoView {
        target: String,
    },
    Drag(DragRequest),
    Action {
        target: String,
        action: String,
    },
    Actions {
        target: String,
    },
    Get {
        target: String,
        attr: GetAttr,
    },
    Is {
        target: String,
        state: IsState,
    },
    Mouse {
        action: MouseAction,
    },
    PermissionsStatus,
    PermissionsRequest {
        permission: String,
    },
    ApprovalsList,
    ApprovalsAdd {
        bundle_id: String,
        scope: ApprovalScope,
    },
    ApprovalsRemove {
        bundle_id: String,
    },
    ApprovalsClear,
    SessionList,
    SessionCurrent,
    SessionClose {
        name: Option<String>,
        all: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotRequest {
    pub interactive: bool,
    pub compact: bool,
    pub depth: Option<usize>,
    pub focused: bool,
    pub app: Option<String>,
    pub window: Option<String>,
    pub urls: bool,
    pub content_boundaries: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScreenshotRequest {
    pub path: Option<String>,
    pub annotate: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClickRequest {
    pub target: String,
    pub y: Option<f64>,
    pub button: MouseButton,
    pub count: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScrollRequest {
    pub target: Option<String>,
    pub direction: ScrollDirection,
    pub amount: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DragRequest {
    pub start: String,
    pub start_y_or_end: String,
    pub end_x: Option<String>,
    pub end_y: Option<String>,
    pub duration_ms: Option<u64>,
    pub steps: Option<u16>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rpc_request_serializes_with_snake_case_method() {
        let request = RpcRequest {
            id: 7,
            session: "default".to_string(),
            request: DaemonRequest::PermissionsStatus,
        };
        let value = serde_json::to_value(request).expect("request serializes");
        assert_eq!(value["request"]["method"], "permissions_status");
    }
}
