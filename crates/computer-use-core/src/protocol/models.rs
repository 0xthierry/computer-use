use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RefId(pub String);

impl RefId {
    pub fn new(value: impl AsRef<str>) -> Self {
        Self(value.as_ref().trim_start_matches('@').to_string())
    }

    pub fn external(&self) -> String {
        format!("@{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Frame {
    pub fn center(&self) -> Point {
        Point {
            x: self.x + self.width / 2.0,
            y: self.y + self.height / 2.0,
        }
    }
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
pub struct ElementLocator {
    pub pid: i32,
    pub path: Vec<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame: Option<Frame>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locator: Option<ElementLocator>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScreenshotInfo {
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
    #[serde(default)]
    pub annotated: bool,
    #[serde(rename = "annotationCount", default)]
    pub annotation_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScreenshotAnnotation {
    #[serde(rename = "refId")]
    pub ref_id: String,
    pub label: String,
    pub frame: Frame,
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
pub struct TargetSpec {
    #[serde(rename = "refId", skip_serializing_if = "Option::is_none")]
    pub ref_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locator: Option<ElementLocator>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point: Option<Point>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame: Option<Frame>,
}

impl TargetSpec {
    pub fn point(x: f64, y: f64) -> Self {
        Self {
            ref_id: None,
            locator: None,
            point: Some(Point { x, y }),
            frame: None,
        }
    }

    pub fn element(ref_id: RefId, element: &ElementInfo) -> Self {
        Self {
            ref_id: Some(ref_id.0),
            locator: element.locator.clone(),
            point: element.frame.as_ref().map(Frame::center),
            frame: element.frame.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PermissionStatus {
    #[serde(rename = "accessibilityTrusted")]
    pub accessibility_trusted: bool,
    #[serde(rename = "screenCapturePreflight")]
    pub screen_capture_preflight: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionResult {
    pub action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    pub method: String,
    #[serde(
        rename = "invalidatedSnapshot",
        skip_serializing_if = "Option::is_none"
    )]
    pub invalidated_snapshot: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ref_id_normalizes_optional_at_prefix() {
        assert_eq!(RefId::new("@e12"), RefId("e12".to_string()));
        assert_eq!(RefId::new("e12"), RefId("e12".to_string()));
        assert_eq!(RefId::new("@e12").external(), "@e12");
    }

    #[test]
    fn target_spec_from_element_preserves_normalized_ref() {
        let element = ElementInfo {
            role: "AXButton".to_string(),
            name: Some("OK".to_string()),
            value: None,
            frame: Some(Frame {
                x: 10.0,
                y: 20.0,
                width: 30.0,
                height: 40.0,
            }),
            actions: vec!["AXPress".to_string()],
            enabled: Some(true),
            focused: Some(false),
            editable: Some(false),
            locator: None,
        };
        let target = TargetSpec::element(RefId::new("@e1"), &element);
        assert_eq!(target.ref_id.as_deref(), Some("e1"));
        assert_eq!(target.point.expect("center").x, 25.0);
    }
}
