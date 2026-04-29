use computer_use_core::{
    AppInfo, AppTargetSpec, ComputerUseConfig, DaemonRequest, ElementInfo, ErrorBody, ErrorCode,
    HelperRequest, RpcRequest, ScreenshotAnnotation, ScreenshotRequest, Snapshot, SnapshotRequest,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::util::{contains_app, helper_error, parse_error, stale_ref};

pub(super) struct DaemonState {
    pub(super) config: ComputerUseConfig,
    pub(super) helper: Option<PathBuf>,
    pub(super) sessions: HashMap<String, SessionState>,
    pub(super) session_approvals: HashMap<String, BTreeSet<String>>,
    pub(super) persistent_approvals: BTreeSet<String>,
}

#[derive(Default)]
pub(super) struct SessionState {
    pub(super) current_app: Option<String>,
    pub(super) snapshot: Option<CachedSnapshot>,
    pub(super) screenshots: Vec<String>,
}

pub(super) struct CachedSnapshot {
    pub(super) snapshot_id: String,
    pub(super) expires_at: Instant,
    pub(super) refs: BTreeMap<String, ElementInfo>,
}

impl DaemonState {
    pub(super) fn new(config: ComputerUseConfig, helper: Option<PathBuf>) -> Self {
        let persistent_approvals = super::approvals::load_persistent_approvals();
        Self {
            config,
            helper,
            sessions: HashMap::new(),
            session_approvals: HashMap::new(),
            persistent_approvals,
        }
    }

    pub(super) fn handle(&mut self, rpc: RpcRequest) -> Result<Value, ErrorBody> {
        match rpc.request {
            DaemonRequest::Apps => self.call_helper(&HelperRequest::ListApps),
            DaemonRequest::Open { target } => self.open_or_activate(&rpc.session, target, true),
            DaemonRequest::Activate { target } => {
                self.open_or_activate(&rpc.session, target, false)
            }
            DaemonRequest::Snapshot(args) => self.snapshot(&rpc.session, args),
            DaemonRequest::Screenshot(args) => self.screenshot(&rpc.session, args),
            DaemonRequest::Click(args) => self.click(&rpc.session, args),
            DaemonRequest::Focus { target } => self.focus(&rpc.session, target),
            DaemonRequest::SetValue { target, value } => {
                self.set_value(&rpc.session, target, value)
            }
            DaemonRequest::TypeText { target, text } => self.type_text(&rpc.session, target, text),
            DaemonRequest::PressKey { key, phase } => self.press_key(&rpc.session, key, phase),
            DaemonRequest::Scroll(args) => self.scroll(&rpc.session, args),
            DaemonRequest::ScrollIntoView { target } => self.scroll_into_view(&rpc.session, target),
            DaemonRequest::Drag(args) => self.drag(&rpc.session, args),
            DaemonRequest::Action { target, action } => self.action(&rpc.session, target, action),
            DaemonRequest::Actions { target } => self.actions(&rpc.session, target),
            DaemonRequest::Get { target, attr } => self.get_attr(&rpc.session, target, attr),
            DaemonRequest::Is { target, state } => self.is_state(&rpc.session, target, state),
            DaemonRequest::Mouse { action } => {
                self.mutating(&rpc.session, HelperRequest::Mouse { action })
            }
            DaemonRequest::PermissionsStatus => {
                self.call_helper(&HelperRequest::Status { prompt: false })
            }
            DaemonRequest::PermissionsRequest { permission } => {
                self.call_helper(&HelperRequest::RequestPermission { permission })
            }
            DaemonRequest::ApprovalsList => Ok(self.approvals_json(&rpc.session)),
            DaemonRequest::ApprovalsAdd { bundle_id, scope } => {
                self.add_approval(&rpc.session, bundle_id, scope)
            }
            DaemonRequest::ApprovalsRemove { bundle_id } => self.remove_approval(bundle_id),
            DaemonRequest::ApprovalsClear => self.clear_approvals(&rpc.session),
            DaemonRequest::SessionList => Ok(self.sessions_json()),
            DaemonRequest::SessionCurrent => Ok(self.session_json(&rpc.session)),
            DaemonRequest::SessionClose { name, all } => {
                Ok(self.close_session(&rpc.session, name, all))
            }
        }
    }

    pub(super) fn session_mut(&mut self, session: &str) -> &mut SessionState {
        self.sessions.entry(session.to_string()).or_default()
    }

    fn open_or_activate(
        &mut self,
        session: &str,
        target: AppTargetSpec,
        open: bool,
    ) -> Result<Value, ErrorBody> {
        let resolved = self.resolve_app_target(&target)?;
        let request = app_helper_request(resolved, open);
        let data = self.call_helper(&request)?;
        let app_id = data
            .pointer("/app/bundleId")
            .and_then(Value::as_str)
            .unwrap_or("");
        self.check_app_policy(app_id)?;
        self.session_mut(session).current_app = Some(app_id.to_string());
        Ok(data)
    }

    fn resolve_app_target(&self, target: &AppTargetSpec) -> Result<AppTargetSpec, ErrorBody> {
        if target.path.is_some() {
            return Ok(target.clone());
        }
        let data = self.call_helper(&HelperRequest::ListApps)?;
        let apps = data
            .get("apps")
            .cloned()
            .map(serde_json::from_value::<Vec<AppInfo>>)
            .transpose()
            .map_err(parse_error)?
            .unwrap_or_default();
        let matched = computer_use_core::match_app(&apps, target)?;
        Ok(AppTargetSpec {
            name: Some(matched.name),
            bundle_id: (!matched.bundle_id.is_empty()).then_some(matched.bundle_id),
            path: matched.path,
        })
    }

    fn snapshot(&mut self, session: &str, args: SnapshotRequest) -> Result<Value, ErrorBody> {
        let request = self.snapshot_request(session, args)?;
        let data = self.call_helper(&request)?;
        let snapshot = serde_json::from_value::<Snapshot>(data.clone()).map_err(parse_error)?;
        self.cache_snapshot(session, &snapshot);
        self.check_app_policy(&snapshot.app.bundle_id)?;
        Ok(data)
    }

    fn screenshot(&mut self, session: &str, args: ScreenshotRequest) -> Result<Value, ErrorBody> {
        let path = args
            .path
            .or_else(|| self.next_screenshot_path(session).ok());
        let annotations = if args.annotate {
            self.screenshot_annotations(session)?
        } else {
            Vec::new()
        };
        let app = self
            .sessions
            .get(session)
            .and_then(|state| state.current_app.clone());
        let data = self.call_helper(&HelperRequest::Screenshot {
            path,
            annotate: args.annotate,
            app,
            annotations,
        })?;
        if let Some(path) = data.get("path").and_then(Value::as_str) {
            self.session_mut(session).screenshots.push(path.to_string());
        }
        Ok(data)
    }

    fn snapshot_request(
        &self,
        session: &str,
        args: SnapshotRequest,
    ) -> Result<HelperRequest, ErrorBody> {
        Ok(HelperRequest::Snapshot {
            app: args.app,
            interactive: args.interactive,
            compact: args.compact,
            depth: args.depth,
            focused: args.focused,
            window: args.window,
            urls: args.urls,
            content_boundaries: args.content_boundaries,
            session: session.to_string(),
            screenshot_path: Some(self.next_screenshot_path(session)?),
        })
    }

    fn cache_snapshot(&mut self, session: &str, snapshot: &Snapshot) {
        let expires_at = Instant::now() + Duration::from_millis(self.config.ref_expiry_ms);
        let state = self.session_mut(session);
        state.current_app = Some(snapshot.app.bundle_id.clone());
        state.snapshot = Some(CachedSnapshot {
            snapshot_id: snapshot.snapshot_id.clone(),
            expires_at,
            refs: snapshot.refs.clone(),
        });
        if let Some(screenshot) = &snapshot.screenshot {
            state.screenshots.push(screenshot.path.clone());
        }
    }

    pub(super) fn next_screenshot_path(&self, session: &str) -> Result<String, ErrorBody> {
        let dir = self.config.screenshot_dir.join(session);
        fs::create_dir_all(&dir)
            .map_err(|error| helper_error(format!("failed to create screenshot dir: {error}")))?;
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_millis());
        Ok(dir
            .join(format!("screenshot-{millis}.png"))
            .to_string_lossy()
            .into_owned())
    }

    fn screenshot_annotations(
        &self,
        session: &str,
    ) -> Result<Vec<ScreenshotAnnotation>, ErrorBody> {
        let cached = self
            .sessions
            .get(session)
            .and_then(|state| state.snapshot.as_ref())
            .ok_or_else(stale_ref)?;
        if cached.expires_at <= Instant::now() {
            return Err(stale_ref());
        }
        let annotations = cached
            .refs
            .iter()
            .filter_map(|(ref_id, element)| {
                element.frame.as_ref().map(|frame| ScreenshotAnnotation {
                    ref_id: ref_id.clone(),
                    label: annotation_label(ref_id, element),
                    frame: frame.clone(),
                })
            })
            .take(120)
            .collect::<Vec<_>>();
        if annotations.is_empty() {
            return Err(stale_ref());
        }
        Ok(annotations)
    }

    fn check_app_policy(&self, bundle_id: &str) -> Result<(), ErrorBody> {
        if contains_app(&self.config.denied_apps, bundle_id) {
            return Err(ErrorBody::new(
                ErrorCode::PolicyDenied,
                format!("app {bundle_id} is denied by config"),
            ));
        }
        if !self.config.allowed_apps.is_empty()
            && !contains_app(&self.config.allowed_apps, bundle_id)
        {
            return Err(ErrorBody::new(
                ErrorCode::PolicyDenied,
                format!("app {bundle_id} is not in allowedApps"),
            ));
        }
        Ok(())
    }
}

fn app_helper_request(target: AppTargetSpec, open: bool) -> HelperRequest {
    let AppTargetSpec {
        name,
        bundle_id,
        path,
    } = target;
    if open {
        HelperRequest::Open {
            app: name,
            bundle_id,
            app_path: path,
        }
    } else {
        HelperRequest::Activate {
            app: name,
            bundle_id,
            app_path: path,
        }
    }
}

fn annotation_label(ref_id: &str, element: &ElementInfo) -> String {
    let detail = element
        .name
        .as_deref()
        .or(element.value.as_deref())
        .unwrap_or(&element.role);
    let truncated = detail.chars().take(32).collect::<String>();
    format!("@{ref_id} {truncated}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_starts_without_sessions() {
        let state = DaemonState::new(ComputerUseConfig::default(), None);
        assert!(state.sessions.is_empty());
    }

    #[test]
    fn app_policy_enforces_allowed_and_denied_lists() {
        let config = ComputerUseConfig {
            allowed_apps: vec!["com.apple.TextEdit".to_string()],
            denied_apps: vec!["com.apple.mail".to_string()],
            ..ComputerUseConfig::default()
        };
        let state = DaemonState::new(config, None);

        assert!(state.check_app_policy("com.apple.TextEdit").is_ok());
        assert_eq!(
            state
                .check_app_policy("com.apple.mail")
                .expect_err("denied")
                .code,
            ErrorCode::PolicyDenied
        );
        assert_eq!(
            state
                .check_app_policy("com.apple.Safari")
                .expect_err("not allowed")
                .code,
            ErrorCode::PolicyDenied
        );
    }

    #[test]
    fn screenshot_annotations_require_a_fresh_snapshot() {
        let state = DaemonState::new(ComputerUseConfig::default(), None);

        assert_eq!(
            state
                .screenshot_annotations("missing")
                .expect_err("missing snapshot")
                .code,
            ErrorCode::StaleRef
        );
    }

    #[test]
    fn screenshot_annotations_use_cached_ref_frames() {
        let mut state = DaemonState::new(ComputerUseConfig::default(), None);
        let frame = computer_use_core::Frame {
            x: 10.0,
            y: 20.0,
            width: 30.0,
            height: 40.0,
        };
        let mut refs = BTreeMap::new();
        refs.insert(
            "e0".to_string(),
            ElementInfo {
                role: "AXButton".to_string(),
                name: Some("OK".to_string()),
                value: None,
                frame: Some(frame.clone()),
                actions: Vec::new(),
                enabled: Some(true),
                focused: None,
                editable: None,
                locator: None,
            },
        );
        state.sessions.insert(
            "default".to_string(),
            SessionState {
                current_app: None,
                snapshot: Some(CachedSnapshot {
                    snapshot_id: "snap_test".to_string(),
                    expires_at: Instant::now() + Duration::from_secs(30),
                    refs,
                }),
                screenshots: Vec::new(),
            },
        );

        let annotations = state
            .screenshot_annotations("default")
            .expect("fresh snapshot annotations");
        assert_eq!(annotations.len(), 1);
        assert_eq!(annotations[0].ref_id, "e0");
        assert_eq!(annotations[0].label, "@e0 OK");
        assert_eq!(annotations[0].frame, frame);
    }
}
