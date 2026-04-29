use computer_use_core::{ApprovalScope, ComputerUseConfig, ErrorBody};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;

use super::state::DaemonState;
use super::util::{helper_error, parse_error};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct PersistentApprovals {
    apps: BTreeSet<String>,
}

impl DaemonState {
    pub(super) fn approvals_json(&self, session: &str) -> Value {
        json!({
            "session": session,
            "sessionApprovals": sorted_set(self.session_approvals.get(session)),
            "persistentApprovals": self.persistent_approvals.iter().cloned().collect::<Vec<_>>()
        })
    }

    pub(super) fn add_approval(
        &mut self,
        session: &str,
        bundle_id: String,
        scope: ApprovalScope,
    ) -> Result<Value, ErrorBody> {
        match scope {
            ApprovalScope::Session => {
                self.session_approvals
                    .entry(session.to_string())
                    .or_default()
                    .insert(bundle_id);
            }
            ApprovalScope::Persist => {
                self.persistent_approvals.insert(bundle_id);
                save_persistent_approvals(&self.persistent_approvals)?;
            }
        }
        Ok(self.approvals_json(session))
    }

    pub(super) fn remove_approval(&mut self, bundle_id: String) -> Result<Value, ErrorBody> {
        for approvals in self.session_approvals.values_mut() {
            approvals.remove(&bundle_id);
        }
        self.persistent_approvals.remove(&bundle_id);
        save_persistent_approvals(&self.persistent_approvals)?;
        Ok(json!({ "removed": bundle_id }))
    }

    pub(super) fn clear_approvals(&mut self, session: &str) -> Result<Value, ErrorBody> {
        self.session_approvals.clear();
        self.persistent_approvals.clear();
        save_persistent_approvals(&self.persistent_approvals)?;
        Ok(self.approvals_json(session))
    }

    pub(super) fn sessions_json(&self) -> Value {
        let sessions = self.sessions.keys().cloned().collect::<Vec<_>>();
        json!({ "sessions": sessions })
    }

    pub(super) fn session_json(&self, session: &str) -> Value {
        let current = self
            .sessions
            .get(session)
            .and_then(|state| state.current_app.clone());
        json!({ "session": session, "currentApp": current })
    }

    pub(super) fn close_session(
        &mut self,
        session: &str,
        name: Option<String>,
        all: bool,
    ) -> Value {
        if all {
            self.sessions.clear();
            return json!({ "closed": "all" });
        }
        let target = name.unwrap_or_else(|| session.to_string());
        self.sessions.remove(&target);
        json!({ "closed": target })
    }
}

pub(super) fn load_persistent_approvals() -> BTreeSet<String> {
    let path = ComputerUseConfig::approvals_path();
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<PersistentApprovals>(&text).ok())
        .map_or_else(BTreeSet::new, |store| store.apps)
}

fn save_persistent_approvals(apps: &BTreeSet<String>) -> Result<(), ErrorBody> {
    let path = ComputerUseConfig::approvals_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| helper_error(error.to_string()))?;
    }
    let store = PersistentApprovals { apps: apps.clone() };
    let body = serde_json::to_string_pretty(&store).map_err(parse_error)?;
    fs::write(path, body).map_err(|error| helper_error(error.to_string()))
}

fn sorted_set(set: Option<&BTreeSet<String>>) -> Vec<String> {
    set.map_or_else(Vec::new, |items| items.iter().cloned().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persistent_approvals_roundtrip_shape() {
        let store = PersistentApprovals {
            apps: BTreeSet::from(["com.apple.TextEdit".to_string()]),
        };
        let value = serde_json::to_value(store).expect("store serializes");
        assert_eq!(value["apps"][0], "com.apple.TextEdit");
    }
}
