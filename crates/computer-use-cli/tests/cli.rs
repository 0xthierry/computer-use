use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;

#[test]
fn doctor_json_returns_standard_success_response() {
    let mut cmd = Command::cargo_bin("computer-use").expect("binary exists");
    cmd.args(["doctor", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"success\": true"))
        .stdout(predicate::str::contains("macos_version"));
}

#[test]
fn optional_stream_and_dashboard_are_explicitly_not_implemented() {
    for args in [
        ["stream", "status", "--json"],
        ["dashboard", "status", "--json"],
    ] {
        let mut cmd = Command::cargo_bin("computer-use").expect("binary exists");
        cmd.args(args)
            .assert()
            .code(2)
            .stderr(predicate::str::contains("not_implemented"))
            .stderr(predicate::str::contains("optional later feature"));
    }
}

#[test]
fn wait_seconds_json_returns_success() {
    let output = Command::cargo_bin("computer-use")
        .expect("binary exists")
        .args(["wait", "--seconds", "0", "--json"])
        .output()
        .expect("command runs");

    assert!(
        output.status.success(),
        "wait failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: Value = serde_json::from_slice(&output.stdout).expect("stdout is JSON");
    assert_eq!(json["success"], true);
    assert_eq!(json["data"]["condition"], "seconds");
}

#[test]
fn batch_stops_on_failure_by_default_and_can_continue() {
    let default = Command::cargo_bin("computer-use")
        .expect("binary exists")
        .args([
            "batch",
            "skills get definitely-missing",
            "skills list",
            "--json",
        ])
        .output()
        .expect("command runs");
    assert!(default.status.success());
    let json: Value = serde_json::from_slice(&default.stdout).expect("stdout is JSON");
    assert_eq!(json["data"]["stoppedOnFailure"], true);
    assert_eq!(
        json["data"]["results"].as_array().expect("results").len(),
        1
    );
    assert_eq!(json["data"]["results"][0]["success"], false);
    assert_eq!(
        json["data"]["results"][0]["error"]["code"],
        "invalid_arguments"
    );

    let continued = Command::cargo_bin("computer-use")
        .expect("binary exists")
        .args([
            "batch",
            "skills get definitely-missing",
            "skills list",
            "--continue-on-error",
            "--json",
        ])
        .output()
        .expect("command runs");
    assert!(continued.status.success());
    let json: Value = serde_json::from_slice(&continued.stdout).expect("stdout is JSON");
    assert_eq!(json["data"]["stoppedOnFailure"], false);
    assert_eq!(
        json["data"]["results"].as_array().expect("results").len(),
        2
    );
    assert_eq!(json["data"]["results"][1]["success"], true);
}

#[test]
fn skills_list_json_returns_bundled_skills() {
    let output = Command::cargo_bin("computer-use")
        .expect("binary exists")
        .args(["skills", "list", "--json"])
        .output()
        .expect("command runs");

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: Value = serde_json::from_slice(&output.stdout).expect("stdout is JSON");
    assert_eq!(json["success"], true);
    assert!(
        json["data"]["skills"]
            .as_array()
            .is_some_and(|items| { items.iter().any(|item| item["name"] == "core") })
    );
}

#[test]
fn config_show_applies_environment_overrides() {
    let output = Command::cargo_bin("computer-use")
        .expect("binary exists")
        .args(["config", "show", "--json"])
        .env("COMPUTER_USE_SCREENSHOT_DIR", "/tmp/computer-use-env-shots")
        .env("COMPUTER_USE_ANNOTATE", "true")
        .env("COMPUTER_USE_MAX_OUTPUT", "1234")
        .env(
            "COMPUTER_USE_ALLOWED_APPS",
            "com.apple.TextEdit, com.apple.calculator",
        )
        .output()
        .expect("command runs");

    assert!(
        output.status.success(),
        "config show failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: Value = serde_json::from_slice(&output.stdout).expect("stdout is JSON");
    assert_eq!(json["data"]["screenshotDir"], "/tmp/computer-use-env-shots");
    assert_eq!(json["data"]["annotate"], true);
    assert_eq!(json["data"]["maxOutput"], 1234);
    assert_eq!(
        json["data"]["allowedApps"],
        serde_json::json!(["com.apple.TextEdit", "com.apple.calculator"])
    );
}
