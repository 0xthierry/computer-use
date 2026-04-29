mod common;

use common::{AppUseGuard, build_helper, run_cli, run_cli_json, skip_if_not_e2e};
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
        "app_enumeration",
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

    for (name, args, expected_stderr) in edge_cases() {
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
fn textedit_open_snapshot_focus_type_flow() {
    if skip_if_not_e2e("textedit_open_snapshot_focus_type_flow") || !accessibility_enabled() {
        return;
    }

    let textedit = AppUseGuard::new("TextEdit", "com.apple.TextEdit");
    if textedit.was_running() {
        eprintln!(
            "skipping TextEdit mutation flow: TextEdit was already running; not safe to close user documents"
        );
        return;
    }

    let safe_text = "computer-use e2e smoke";
    let opened = run_cli_json(&["open", "TextEdit", "--json"]);
    assert_eq!(
        opened.pointer("/data/app/bundleId").and_then(Value::as_str),
        Some("com.apple.TextEdit")
    );

    let _ = run_cli_json(&["press", "Escape", "--json"]);
    let _ = run_cli_json(&["press", "Command+N", "--json"]);
    let snapshot = run_cli_json(&["snapshot", "--app", "TextEdit", "-i", "--json"]);
    let editable_ref = find_editable_ref(&snapshot)
        .unwrap_or_else(|| panic!("snapshot did not include an editable ref: {snapshot:#}"));

    let _ = run_cli_json(&["focus", &editable_ref, "--json"]);
    let _ = run_cli_json(&["keyboard", "type", safe_text, "--json"]);
    let after = run_cli_json(&["snapshot", "--app", "TextEdit", "--json"]);
    assert!(
        snapshot_contains_text(&after, safe_text),
        "typed text was not visible in follow-up snapshot"
    );
}

#[test]
fn root_window_ref_axraise_action_flow() {
    if skip_if_not_e2e("root_window_ref_axraise_action_flow") || !accessibility_enabled() {
        return;
    }

    let _calculator = AppUseGuard::new("Calculator", "com.apple.calculator");
    let session = "root-window-axraise-e2e";
    let _ = run_cli_json(&["--session", session, "open", "Calculator", "--json"]);
    let snapshot = run_cli_json(&[
        "--session",
        session,
        "snapshot",
        "--app",
        "Calculator",
        "-i",
        "--json",
    ]);
    let target_ref = find_ref_with_action(&snapshot, "AXRaise").unwrap_or_else(|| {
        eprintln!("skipping root/window AXRaise flow: snapshot has no AXRaise ref");
        String::new()
    });
    if target_ref.is_empty() {
        return;
    }

    let actions = run_cli_json(&["--session", session, "actions", &target_ref, "--json"]);
    assert!(
        actions
            .pointer("/data/actions")
            .and_then(Value::as_array)
            .is_some_and(|items| items.iter().any(|item| item == "AXRaise")),
        "{target_ref} did not report AXRaise: {actions:#}"
    );

    let result = run_cli_json(&[
        "--session",
        session,
        "action",
        &target_ref,
        "AXRaise",
        "--json",
    ]);
    assert_eq!(
        result.pointer("/data/action").and_then(Value::as_str),
        Some("AXRaise")
    );
}

#[test]
fn screenshot_flow_when_screen_recording_is_granted() {
    if skip_if_not_e2e("screenshot_flow_when_screen_recording_is_granted")
        || !screen_recording_enabled()
    {
        return;
    }

    let _textedit = AppUseGuard::new("TextEdit", "com.apple.TextEdit");
    let _ = run_cli_json(&["open", "TextEdit", "--json"]);
    let json = run_cli_json(&["screenshot", "target/e2e/screenshot.png", "--json"]);
    let path = json
        .pointer("/data/path")
        .and_then(Value::as_str)
        .expect("screenshot path");
    assert!(
        std::path::Path::new(path).exists(),
        "screenshot file should exist: {path}"
    );
    assert!(
        json.pointer("/data/width")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            > 0
    );
    assert!(
        json.pointer("/data/height")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            > 0
    );
}

#[test]
fn annotated_screenshot_uses_snapshot_refs_when_permissions_are_granted() {
    if skip_if_not_e2e("annotated_screenshot_uses_snapshot_refs_when_permissions_are_granted")
        || !accessibility_enabled()
        || !screen_recording_enabled()
    {
        return;
    }

    let _calculator = AppUseGuard::new("Calculator", "com.apple.calculator");
    let session = "annotated-screenshot-e2e";
    let _ = run_cli_json(&["--session", session, "open", "Calculator", "--json"]);
    let snapshot = run_cli_json(&[
        "--session",
        session,
        "snapshot",
        "--app",
        "Calculator",
        "-i",
        "--json",
    ]);
    assert!(
        snapshot
            .pointer("/data/refs")
            .and_then(Value::as_object)
            .is_some_and(|refs| refs.values().any(|info| info.get("frame").is_some())),
        "snapshot should include at least one framed ref for annotation: {snapshot:#}"
    );

    let json = run_cli_json(&[
        "--session",
        session,
        "screenshot",
        "target/e2e/screenshot-annotated.png",
        "--annotate",
        "--json",
    ]);
    let path = json
        .pointer("/data/path")
        .and_then(Value::as_str)
        .expect("annotated screenshot path");
    assert!(
        std::path::Path::new(path).exists(),
        "annotated screenshot file should exist: {path}"
    );
    assert_eq!(
        json.pointer("/data/annotated").and_then(Value::as_bool),
        Some(true)
    );
    assert!(
        json.pointer("/data/annotationCount")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            > 0,
        "annotated screenshot should report drawn annotations: {json:#}"
    );
}

fn edge_cases() -> Vec<(&'static str, &'static [&'static str], &'static str)> {
    vec![
        ("missing open app", &["open", "--json"], "required"),
        (
            "invalid mouse button",
            &["mouse", "down", "sideways", "--json"],
            "invalid value",
        ),
        (
            "missing get attr name",
            &["get", "attr", "@e1", "--json"],
            "required",
        ),
        (
            "unknown command",
            &["definitely-not-a-command", "--json"],
            "unrecognized subcommand",
        ),
    ]
}

fn accessibility_enabled() -> bool {
    let status = run_cli_json(&["permissions", "status", "--json"]);
    let enabled = status
        .pointer("/data/accessibilityTrusted")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !enabled {
        eprintln!("skipping TextEdit flow: Accessibility permission is not granted");
    }
    enabled
}

fn screen_recording_enabled() -> bool {
    let status = run_cli_json(&["permissions", "status", "--json"]);
    let enabled = status
        .pointer("/data/screenCapturePreflight")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !enabled {
        eprintln!("skipping screenshot flow: Screen Recording permission is not granted");
    }
    enabled
}

fn find_editable_ref(snapshot: &Value) -> Option<String> {
    snapshot
        .pointer("/data/refs")
        .and_then(Value::as_object)?
        .iter()
        .find_map(|(name, info)| {
            let editable = info
                .get("editable")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            editable.then(|| format!("@{name}"))
        })
}

fn find_ref_with_action(snapshot: &Value, action: &str) -> Option<String> {
    snapshot
        .pointer("/data/refs")
        .and_then(Value::as_object)?
        .iter()
        .find_map(|(name, info)| {
            info.get("actions")
                .and_then(Value::as_array)
                .is_some_and(|actions| actions.iter().any(|item| item == action))
                .then(|| format!("@{name}"))
        })
}

fn snapshot_contains_text(snapshot: &Value, text: &str) -> bool {
    snapshot
        .pointer("/data/tree")
        .and_then(Value::as_str)
        .is_some_and(|tree| tree.contains(text))
        || snapshot
            .pointer("/data/refs")
            .and_then(Value::as_object)
            .is_some_and(|refs| {
                refs.values().any(|info| {
                    info.get("value")
                        .and_then(Value::as_str)
                        .is_some_and(|value| value.contains(text))
                })
            })
}
