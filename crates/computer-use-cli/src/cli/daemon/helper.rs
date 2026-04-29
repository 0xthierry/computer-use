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
    match serde_json::from_slice::<HelperEnvelope>(&output.stdout) {
        Ok(envelope) => parse_helper_envelope(envelope),
        Err(error) if output.status.success() => Err(parse_error(error)),
        Err(_) => Err(helper_status_error(helper, &output)),
    }
}

fn parse_helper_envelope(envelope: HelperEnvelope) -> Result<Value, ErrorBody> {
    match (envelope.success, envelope.data, envelope.error) {
        (true, Some(data), _) => Ok(data),
        (true, None, _) => Ok(json!({})),
        (false, _, Some(error)) => Err(error),
        (false, _, None) => Err(helper_error("helper returned an error without details")),
    }
}

fn helper_status_error(helper: &Path, output: &std::process::Output) -> ErrorBody {
    let stderr = String::from_utf8_lossy(&output.stderr);
    helper_error(format!(
        "{} exited with {}: {stderr}",
        helper.display(),
        output.status
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use computer_use_core::ErrorCode;
    use std::os::unix::process::ExitStatusExt;
    use std::process::{ExitStatus, Output};

    fn output(status: i32, stdout: &str, stderr: &str) -> Output {
        Output {
            status: ExitStatus::from_raw(status << 8),
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        }
    }

    #[test]
    fn parses_success_json_when_helper_exits_successfully() {
        let parsed = parse_helper_output(
            Path::new("/tmp/helper"),
            output(0, r#"{"success":true,"data":{"ok":true}}"#, ""),
        )
        .expect("success envelope parses");

        assert_eq!(parsed, json!({ "ok": true }));
    }

    #[test]
    fn surfaces_structured_error_json_even_when_helper_exits_nonzero() {
        let error = parse_helper_output(
            Path::new("/tmp/helper"),
            output(
                1,
                r#"{"success":false,"error":{"code":"stale_ref","message":"Could not resolve target element"}}"#,
                "",
            ),
        )
        .expect_err("structured helper error should surface");

        assert_eq!(error.code, ErrorCode::StaleRef);
        assert_eq!(error.message, "Could not resolve target element");
    }

    #[test]
    fn falls_back_to_helper_unavailable_for_nonzero_stderr_only() {
        let error = parse_helper_output(Path::new("/tmp/helper"), output(1, "", "boom"))
            .expect_err("stderr-only helper failure should fall back");

        assert_eq!(error.code, ErrorCode::HelperUnavailable);
        assert!(
            error
                .message
                .contains("/tmp/helper exited with exit status: 1: boom")
        );
    }

    #[test]
    fn falls_back_to_helper_unavailable_for_nonzero_malformed_stdout() {
        let error = parse_helper_output(Path::new("/tmp/helper"), output(1, "not json", "bad"))
            .expect_err("malformed nonzero helper stdout should fall back");

        assert_eq!(error.code, ErrorCode::HelperUnavailable);
        assert!(
            error
                .message
                .contains("/tmp/helper exited with exit status: 1: bad")
        );
    }

    #[test]
    fn reports_parse_error_for_success_status_malformed_stdout() {
        let error = parse_helper_output(Path::new("/tmp/helper"), output(0, "not json", ""))
            .expect_err("malformed successful helper stdout should be a parse error");

        assert_eq!(error.code, ErrorCode::Io);
        assert!(error.message.contains("failed to parse protocol data"));
    }
}
