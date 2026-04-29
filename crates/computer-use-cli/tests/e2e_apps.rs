mod common;

use common::{AppUseGuard, run_cli_json, skip_if_not_e2e};
use serde_json::Value;

#[test]
fn partial_case_app_open_wait_snapshot_flow() {
    if skip_if_not_e2e("partial_case_app_open_wait_snapshot_flow") || !accessibility_enabled() {
        return;
    }

    let _calculator = AppUseGuard::new("Calculator", "com.apple.calculator");
    let session = "partial-app-open-wait-e2e";
    let opened = run_cli_json(&["--session", session, "open", "calc", "--json"]);
    assert_eq!(
        opened.pointer("/data/app/bundleId").and_then(Value::as_str),
        Some("com.apple.calculator")
    );

    let waited = run_cli_json(&[
        "--session",
        session,
        "wait",
        "--app",
        "calculator",
        "--frontmost",
        "--timeout-ms",
        "5000",
        "--json",
    ]);
    assert_eq!(
        waited.pointer("/data/condition").and_then(Value::as_str),
        Some("frontmost")
    );

    let snapshot = run_cli_json(&[
        "--session",
        session,
        "snapshot",
        "--app",
        "calc",
        "-i",
        "--json",
    ]);
    assert!(
        snapshot
            .pointer("/data/refs")
            .and_then(Value::as_object)
            .is_some_and(|refs| !refs.is_empty()),
        "partial app snapshot should include refs: {snapshot:#}"
    );
}

fn accessibility_enabled() -> bool {
    let status = run_cli_json(&["permissions", "status", "--json"]);
    let enabled = status
        .pointer("/data/accessibilityTrusted")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !enabled {
        eprintln!("skipping app open/wait flow: Accessibility permission is not granted");
    }
    enabled
}
