mod common;

use common::{build_helper, run_cli, run_cli_json, skip_if_not_e2e};
use serde_json::Value;
use std::process::Command as ProcessCommand;

#[test]
fn helper_status_smoke_reports_real_permission_booleans() {
    if skip_if_not_e2e("helper_status_smoke_reports_real_permission_booleans") {
        return;
    }

    let helper_path = build_helper();
    let output = ProcessCommand::new(&helper_path)
        .arg("status")
        .output()
        .unwrap_or_else(|error| panic!("failed to run {} status: {error}", helper_path.display()));

    assert!(
        output.status.success(),
        "helper status failed\nstatus: {}\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let json: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "helper status did not emit JSON: {error}\nstdout:\n{}",
            String::from_utf8_lossy(&output.stdout)
        )
    });

    assert_eq!(json.get("success").and_then(Value::as_bool), Some(true));
    assert!(
        json.pointer("/data/accessibilityTrusted")
            .is_some_and(Value::is_boolean)
    );
    assert!(
        json.pointer("/data/screenCapturePreflight")
            .is_some_and(Value::is_boolean)
    );
}

#[test]
fn cli_doctor_json_contract_includes_required_checks() {
    if skip_if_not_e2e("cli_doctor_json_contract_includes_required_checks") {
        return;
    }

    let json = run_cli_json(&["doctor", "--json"]);
    assert_eq!(json.get("success").and_then(Value::as_bool), Some(true));

    let checks = json
        .pointer("/data/checks")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("doctor response missing data.checks array: {json:#}"));

    for required in [
        "macos_version",
        "helper_app",
        "accessibility_permission",
        "screen_recording_permission",
        "daemon",
    ] {
        assert!(
            checks
                .iter()
                .any(|check| check.get("name").and_then(Value::as_str) == Some(required)),
            "doctor response missing check {required}: {json:#}"
        );
    }
}

#[test]
fn cli_edge_cases_return_clear_errors_without_side_effects() {
    if skip_if_not_e2e("cli_edge_cases_return_clear_errors_without_side_effects") {
        return;
    }

    for (name, args, expected_stderr) in [
        (
            "missing open app",
            ["open", "--json"].as_slice(),
            "required",
        ),
        (
            "invalid mouse button",
            ["mouse", "down", "sideways", "--json"].as_slice(),
            "invalid value",
        ),
        (
            "missing get attr name",
            ["get", "attr", "@e1", "--json"].as_slice(),
            "required",
        ),
        (
            "unknown command",
            ["definitely-not-a-command", "--json"].as_slice(),
            "unrecognized subcommand",
        ),
    ] {
        let output = run_cli(args);
        assert!(!output.status.success(), "{name} should fail");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(expected_stderr),
            "{name} stderr should contain {expected_stderr:?}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn helper_unknown_command_returns_error_json() {
    if skip_if_not_e2e("helper_unknown_command_returns_error_json") {
        return;
    }

    let helper_path = build_helper();
    let output = ProcessCommand::new(&helper_path)
        .arg("definitely-unknown")
        .output()
        .unwrap_or_else(|error| panic!("failed to run {}: {error}", helper_path.display()));

    assert_eq!(output.status.code(), Some(64));
    let json: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "helper unknown-command response did not emit JSON: {error}\nstdout:\n{}",
            String::from_utf8_lossy(&output.stdout)
        )
    });
    assert_eq!(json.get("success").and_then(Value::as_bool), Some(false));
    assert_eq!(
        json.pointer("/error/code").and_then(Value::as_str),
        Some("unknown_command")
    );
}

#[test]
#[ignore = "future TextEdit flow requires implemented helper-backed open/snapshot/click/type commands"]
fn textedit_open_snapshot_click_type_flow() {
    if skip_if_not_e2e("textedit_open_snapshot_click_type_flow") {
        return;
    }

    panic!("TextEdit E2E flow is blocked until helper-backed commands are implemented");
}

#[test]
#[ignore = "future screenshot flow requires implemented helper-backed snapshot/screenshot commands and Screen Recording permission"]
fn screenshot_and_annotated_screenshot_flow() {
    if skip_if_not_e2e("screenshot_and_annotated_screenshot_flow") {
        return;
    }

    panic!("Screenshot E2E flow is blocked until helper-backed screenshot support is implemented");
}
