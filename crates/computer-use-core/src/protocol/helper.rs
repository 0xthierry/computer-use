use serde::{Deserialize, Serialize};

use crate::policy::{MouseButton, ScrollDirection};

use super::actions::{GetAttr, IsState, KeyPhase, MouseAction};
use super::models::{
    ActionResult, AppInfo, PermissionStatus, ScreenshotAnnotation, ScreenshotInfo, Snapshot,
    TargetSpec,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "method", content = "params", rename_all = "snake_case")]
pub enum HelperRequest {
    Status {
        prompt: bool,
    },
    RequestPermission {
        permission: String,
    },
    ListApps,
    Open {
        app: Option<String>,
        bundle_id: Option<String>,
        app_path: Option<String>,
    },
    Activate {
        app: Option<String>,
        bundle_id: Option<String>,
        app_path: Option<String>,
    },
    Snapshot {
        app: Option<String>,
        interactive: bool,
        compact: bool,
        depth: Option<usize>,
        focused: bool,
        window: Option<String>,
        urls: bool,
        content_boundaries: bool,
        session: String,
        screenshot_path: Option<String>,
    },
    Screenshot {
        path: Option<String>,
        annotate: bool,
        app: Option<String>,
        annotations: Vec<ScreenshotAnnotation>,
    },
    Click {
        target: Box<TargetSpec>,
        button: MouseButton,
        count: u8,
    },
    Focus {
        target: Box<TargetSpec>,
    },
    SetValue {
        target: Box<TargetSpec>,
        value: String,
    },
    TypeText {
        target: Option<Box<TargetSpec>>,
        text: String,
    },
    PressKey {
        key: String,
        phase: KeyPhase,
    },
    Scroll {
        target: Option<Box<TargetSpec>>,
        direction: ScrollDirection,
        amount: f64,
    },
    ScrollIntoView {
        target: Box<TargetSpec>,
    },
    Drag {
        start: Box<TargetSpec>,
        end: Box<TargetSpec>,
        duration_ms: Option<u64>,
        steps: Option<u16>,
    },
    Action {
        target: Box<TargetSpec>,
        action: String,
    },
    Actions {
        target: Box<TargetSpec>,
    },
    Get {
        target: Box<TargetSpec>,
        attr: GetAttr,
    },
    Is {
        target: Box<TargetSpec>,
        state: IsState,
    },
    Mouse {
        action: MouseAction,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum HelperResponse {
    Permissions(PermissionStatus),
    Apps { apps: Vec<AppInfo> },
    App { app: AppInfo },
    Snapshot(Box<Snapshot>),
    Screenshot(ScreenshotInfo),
    Action(ActionResult),
    Actions { actions: Vec<String> },
    Value(serde_json::Value),
}
