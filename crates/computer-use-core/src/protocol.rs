use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::policy::{MouseButton, ScrollDirection};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RefId(pub String);

impl RefId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into().trim_start_matches('@').to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppInfo {
    pub name: String,
    #[serde(rename = "bundleId")]
    pub bundle_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<i32>,
    pub running: bool,
    pub frontmost: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowInfo {
    pub title: String,
    pub frame: Frame,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ElementInfo {
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame: Option<Frame>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focused: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub editable: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScreenshotInfo {
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub session: String,
    #[serde(rename = "snapshotId")]
    pub snapshot_id: String,
    pub app: AppInfo,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<WindowInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screenshot: Option<ScreenshotInfo>,
    pub tree: String,
    pub refs: BTreeMap<String, ElementInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "method", content = "params", rename_all = "snake_case")]
pub enum HelperRequest {
    ListApps,
    Open {
        app: String,
    },
    Activate {
        app: String,
    },
    Snapshot {
        app: Option<String>,
        interactive: bool,
    },
    Screenshot {
        path: Option<String>,
        annotate: bool,
    },
    Click {
        target: String,
        button: MouseButton,
        count: u8,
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
    },
    Scroll {
        target: Option<String>,
        direction: ScrollDirection,
        amount: f64,
    },
    Drag {
        start: String,
        end: String,
        duration_ms: Option<u64>,
    },
    Action {
        target: String,
        action: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum HelperResponse {
    Apps {
        apps: Vec<AppInfo>,
    },
    Snapshot(Box<Snapshot>),
    Screenshot(ScreenshotInfo),
    Action {
        action: String,
        target: String,
        method: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ref_id_normalizes_optional_at_prefix() {
        assert_eq!(RefId::new("@e12"), RefId("e12".to_string()));
        assert_eq!(RefId::new("e12"), RefId("e12".to_string()));
    }
}
