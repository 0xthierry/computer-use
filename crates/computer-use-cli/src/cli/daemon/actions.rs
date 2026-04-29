use computer_use_core::{
    ClickRequest, DragRequest, ErrorBody, GetAttr, HelperRequest, IsState, KeyPhase, ScrollRequest,
    TargetSpec,
};
use serde_json::{Value, json};
use std::time::Instant;

use super::state::DaemonState;
use super::util::{parse_f64, stale_ref};

impl DaemonState {
    pub(super) fn click(&mut self, session: &str, args: ClickRequest) -> Result<Value, ErrorBody> {
        let target = self.resolve_click_target(session, &args.target, args.y)?;
        self.mutating(
            session,
            HelperRequest::Click {
                target: Box::new(target),
                button: args.button,
                count: args.count,
            },
        )
    }

    pub(super) fn focus(&mut self, session: &str, target: String) -> Result<Value, ErrorBody> {
        self.target_action(session, &target, |target| HelperRequest::Focus { target })
    }

    pub(super) fn set_value(
        &mut self,
        session: &str,
        target: String,
        value: String,
    ) -> Result<Value, ErrorBody> {
        self.target_action(session, &target, |target| HelperRequest::SetValue {
            target,
            value,
        })
    }

    pub(super) fn type_text(
        &mut self,
        session: &str,
        target: Option<String>,
        text: String,
    ) -> Result<Value, ErrorBody> {
        let target = target
            .map(|value| self.resolve_ref(session, &value).map(Box::new))
            .transpose()?;
        self.mutating(session, HelperRequest::TypeText { target, text })
    }

    pub(super) fn press_key(
        &mut self,
        session: &str,
        key: String,
        phase: KeyPhase,
    ) -> Result<Value, ErrorBody> {
        self.mutating(session, HelperRequest::PressKey { key, phase })
    }

    pub(super) fn scroll(
        &mut self,
        session: &str,
        args: ScrollRequest,
    ) -> Result<Value, ErrorBody> {
        let target = args
            .target
            .map(|value| self.resolve_ref(session, &value).map(Box::new))
            .transpose()?;
        self.mutating(
            session,
            HelperRequest::Scroll {
                target,
                direction: args.direction,
                amount: args.amount,
            },
        )
    }

    pub(super) fn scroll_into_view(
        &mut self,
        session: &str,
        target: String,
    ) -> Result<Value, ErrorBody> {
        self.target_action(session, &target, |target| HelperRequest::ScrollIntoView {
            target,
        })
    }

    pub(super) fn drag(&mut self, session: &str, args: DragRequest) -> Result<Value, ErrorBody> {
        let duration_ms = args.duration_ms;
        let steps = args.steps;
        let (start, end) = self.resolve_drag_targets(session, args)?;
        self.mutating(
            session,
            HelperRequest::Drag {
                start: Box::new(start),
                end: Box::new(end),
                duration_ms,
                steps,
            },
        )
    }

    pub(super) fn action(
        &mut self,
        session: &str,
        target: String,
        action: String,
    ) -> Result<Value, ErrorBody> {
        self.target_action(session, &target, |target| HelperRequest::Action {
            target,
            action,
        })
    }

    pub(super) fn actions(&mut self, session: &str, target: String) -> Result<Value, ErrorBody> {
        self.read_target(session, &target, |target| HelperRequest::Actions { target })
    }

    pub(super) fn get_attr(
        &mut self,
        session: &str,
        target: String,
        attr: GetAttr,
    ) -> Result<Value, ErrorBody> {
        self.read_target(session, &target, |target| HelperRequest::Get {
            target,
            attr,
        })
    }

    pub(super) fn is_state(
        &mut self,
        session: &str,
        target: String,
        state: IsState,
    ) -> Result<Value, ErrorBody> {
        self.read_target(session, &target, |target| HelperRequest::Is {
            target,
            state,
        })
    }

    pub(super) fn mutating(
        &mut self,
        session: &str,
        request: HelperRequest,
    ) -> Result<Value, ErrorBody> {
        let invalidated = self.invalidate_snapshot(session);
        let mut data = self.call_helper(&request)?;
        if let (Some(snapshot_id), Some(object)) = (invalidated, data.as_object_mut()) {
            object.insert("invalidatedSnapshot".to_string(), json!(snapshot_id));
        }
        Ok(data)
    }

    fn target_action<F>(
        &mut self,
        session: &str,
        target: &str,
        build: F,
    ) -> Result<Value, ErrorBody>
    where
        F: FnOnce(Box<TargetSpec>) -> HelperRequest,
    {
        let target = Box::new(self.resolve_ref(session, target)?);
        self.mutating(session, build(target))
    }

    fn read_target<F>(&mut self, session: &str, target: &str, build: F) -> Result<Value, ErrorBody>
    where
        F: FnOnce(Box<TargetSpec>) -> HelperRequest,
    {
        let target = Box::new(self.resolve_ref(session, target)?);
        self.call_helper(&build(target))
    }

    fn resolve_click_target(
        &self,
        session: &str,
        target: &str,
        y: Option<f64>,
    ) -> Result<TargetSpec, ErrorBody> {
        if let Some(y) = y {
            return Ok(TargetSpec::point(parse_f64(target, "x coordinate")?, y));
        }
        self.resolve_ref(session, target)
    }

    fn resolve_drag_targets(
        &self,
        session: &str,
        args: DragRequest,
    ) -> Result<(TargetSpec, TargetSpec), ErrorBody> {
        match (args.end_x, args.end_y) {
            (Some(end_x), Some(end_y)) => Ok((
                TargetSpec::point(
                    parse_f64(&args.start, "start x")?,
                    parse_f64(&args.start_y_or_end, "start y")?,
                ),
                TargetSpec::point(parse_f64(&end_x, "end x")?, parse_f64(&end_y, "end y")?),
            )),
            _ => Ok((
                self.resolve_ref(session, &args.start)?,
                self.resolve_ref(session, &args.start_y_or_end)?,
            )),
        }
    }

    fn resolve_ref(&self, session: &str, target: &str) -> Result<TargetSpec, ErrorBody> {
        let cached = self
            .sessions
            .get(session)
            .and_then(|state| state.snapshot.as_ref())
            .ok_or_else(stale_ref)?;
        if cached.expires_at <= Instant::now() {
            return Err(stale_ref());
        }
        let ref_id = computer_use_core::RefId::new(target);
        let element = cached.refs.get(&ref_id.0).ok_or_else(stale_ref)?;
        Ok(TargetSpec::element(ref_id, element))
    }

    fn invalidate_snapshot(&mut self, session: &str) -> Option<String> {
        self.session_mut(session)
            .snapshot
            .take()
            .map(|snapshot| snapshot.snapshot_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_ref_has_expected_code() {
        assert_eq!(stale_ref().code, computer_use_core::ErrorCode::StaleRef);
    }
}
