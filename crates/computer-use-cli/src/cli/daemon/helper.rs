use computer_use_core::{ErrorBody, HelperRequest};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::Write;
use std::path::Path;
use std::process::{Command as ProcessCommand, Stdio};

use super::state::DaemonState;
use super::util::{helper_error, helper_missing, parse_error};

#[derive(Debug, Deserialize)]
struct HelperEnvelope {
    success: bool,
    data: Option<Value>,
    error: Option<ErrorBody>,
}

impl DaemonState {
    pub(super) fn call_helper(&self, request: &HelperRequest) -> Result<Value, ErrorBody> {
        let helper = self.helper.as_ref().ok_or_else(helper_missing)?;
        let mut child = ProcessCommand::new(helper)
            .arg("json")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| helper_error(format!("failed to start helper: {error}")))?;
        write_helper_stdin(&mut child, request)?;
        let output = child
            .wait_with_output()
            .map_err(|error| helper_error(error.to_string()))?;
        parse_helper_output(helper, output)
    }
}

fn write_helper_stdin(
    child: &mut std::process::Child,
    request: &HelperRequest,
) -> Result<(), ErrorBody> {
    let stdin = child
        .stdin
        .as_mut()
        .ok_or_else(|| helper_error("helper stdin is unavailable"))?;
    let body = serde_json::to_vec(request).map_err(parse_error)?;
    stdin
        .write_all(&body)
        .map_err(|error| helper_error(error.to_string()))
}

fn parse_helper_output(helper: &Path, output: std::process::Output) -> Result<Value, ErrorBody> {
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(helper_error(format!(
            "{} exited with {}: {stderr}",
            helper.display(),
            output.status
        )));
    }
    let envelope = serde_json::from_slice::<HelperEnvelope>(&output.stdout).map_err(parse_error)?;
    match (envelope.success, envelope.data, envelope.error) {
        (true, Some(data), _) => Ok(data),
        (true, None, _) => Ok(json!({})),
        (false, _, Some(error)) => Err(error),
        (false, _, None) => Err(helper_error("helper returned an error without details")),
    }
}
