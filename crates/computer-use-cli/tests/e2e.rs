use assert_cmd::Command;
use serde_json::Value;
use std::{env, path::PathBuf, process::Command as ProcessCommand};

fn e2e_enabled() -> bool {
    env::var("COMPUTER_USE_E2E").is_ok_and(|value| value == "1")
}

fn skip_if_not_e2e(test_name: &str) -> bool {
    if e2e_enabled() {
        false
    } else {
        eprintln!("skipping {test_name}: set COMPUTER_USE_E2E=1 to run gated E2E tests");
        true
    }
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("computer-use-cli has crates parent")
        .parent()
        .expect("crates has repository parent")
        .to_path_buf()
}

fn build_helper() -> PathBuf {
    let root = repo_root();
    let script = root.join("scripts/build-helper-swiftc.sh");
    let output = ProcessCommand::new(&script)
        .current_dir(&root)
        .output()
        .unwrap_or_else(|error| panic!("failed to run {}: {error}", script.display()));

    assert!(
        output.status.success(),
        "helper build failed\nstatus: {}\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let helper_path = root.join("target/helper/ComputerUseHelper");
    assert!(
        helper_path.exists(),
        "expected helper at {}; build stdout was {}",
        helper_path.display(),
        String::from_utf8_lossy(&output.stdout)
    );
    helper_path
}

fn run_cli(args: &[&str]) -> std::process::Output {
    Command::cargo_bin("computer-use")
        .expect("computer-use binary exists")
        .args(args)
        .output()
        .expect("computer-use command runs")
}

fn run_cli_json(args: &[&str]) -> Value {
    let output = run_cli(args);

    assert!(
        output.status.success(),
        "computer-use {:?} failed\nstatus: {}\nstdout:\n{}\nstderr:\n{}",
        args,
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    parse_stdout_json(args, &output)
}

fn parse_stdout_json(args: &[&str], output: &std::process::Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "failed to parse JSON stdout for computer-use {:?}: {error}\nstdout:\n{}",
            args,
            String::from_utf8_lossy(&output.stdout)
        )
    })
}

fn parse_stderr_json(args: &[&str], output: &std::process::Output) -> Value {
    serde_json::from_slice(&output.stderr).unwrap_or_else(|error| {
        panic!(
            "failed to parse JSON stderr for computer-use {:?}: {error}\nstderr:\n{}",
            args,
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn assert_not_implemented_contract(name: &str, args: &[&str]) {
    let output = run_cli(args);
    assert_eq!(
        output.status.code(),
        Some(2),
        "{name} should return exit 2 while helper-backed execution is not implemented\nargs: {:?}\nstdout:\n{}\nstderr:\n{}",
        args,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let json = parse_stderr_json(args, &output);
    assert_eq!(
        json.get("success").and_then(Value::as_bool),
        Some(false),
        "{name}: {json:#}"
    );
    assert_eq!(
        json.pointer("/error/code").and_then(Value::as_str),
        Some("not_implemented"),
        "{name}: {json:#}"
    );
    assert!(
        json.pointer("/error/message")
            .and_then(Value::as_str)
            .is_some_and(|message| message.contains("daemon/helper execution path")),
        "{name}: {json:#}"
    );
}

fn assert_success_contract(name: &str, args: &[&str]) -> Value {
    let json = run_cli_json(args);
    assert_eq!(
        json.get("success").and_then(Value::as_bool),
        Some(true),
        "{name}: {json:#}"
    );
    json
}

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
            .is_some_and(Value::is_boolean),
        "data.accessibilityTrusted must be a boolean: {json:#}"
    );
    assert!(
        json.pointer("/data/screenCapturePreflight")
            .is_some_and(Value::is_boolean),
        "data.screenCapturePreflight must be a boolean: {json:#}"
    );
}

#[test]
fn every_current_cli_command_has_gated_e2e_contract_coverage() {
    if skip_if_not_e2e("every_current_cli_command_has_gated_e2e_contract_coverage") {
        return;
    }

    for (name, args) in [
        ("root help", vec!["--help"]),
        ("apps help", vec!["apps", "--help"]),
        ("open help", vec!["open", "--help"]),
        ("activate help", vec!["activate", "--help"]),
        ("snapshot help", vec!["snapshot", "--help"]),
        ("screenshot help", vec!["screenshot", "--help"]),
        ("click help", vec!["click", "--help"]),
        ("dblclick help", vec!["dblclick", "--help"]),
        ("rightclick help", vec!["rightclick", "--help"]),
        ("focus help", vec!["focus", "--help"]),
        ("fill help", vec!["fill", "--help"]),
        ("set-value help", vec!["set-value", "--help"]),
        ("type help", vec!["type", "--help"]),
        ("keyboard help", vec!["keyboard", "--help"]),
        ("keyboard type help", vec!["keyboard", "type", "--help"]),
        ("press help", vec!["press", "--help"]),
        ("keydown help", vec!["keydown", "--help"]),
        ("keyup help", vec!["keyup", "--help"]),
        ("scroll help", vec!["scroll", "--help"]),
        ("scrollintoview help", vec!["scrollintoview", "--help"]),
        ("drag help", vec!["drag", "--help"]),
        ("action help", vec!["action", "--help"]),
        ("actions help", vec!["actions", "--help"]),
        ("get help", vec!["get", "--help"]),
        ("get text help", vec!["get", "text", "--help"]),
        ("get value help", vec!["get", "value", "--help"]),
        ("get attr help", vec!["get", "attr", "--help"]),
        ("get box help", vec!["get", "box", "--help"]),
        ("is help", vec!["is", "--help"]),
        ("is enabled help", vec!["is", "enabled", "--help"]),
        ("is focused help", vec!["is", "focused", "--help"]),
        ("is visible help", vec!["is", "visible", "--help"]),
        ("mouse help", vec!["mouse", "--help"]),
        ("mouse move help", vec!["mouse", "move", "--help"]),
        ("mouse down help", vec!["mouse", "down", "--help"]),
        ("mouse up help", vec!["mouse", "up", "--help"]),
        ("mouse click help", vec!["mouse", "click", "--help"]),
        ("mouse wheel help", vec!["mouse", "wheel", "--help"]),
        ("batch help", vec!["batch", "--help"]),
        ("install help", vec!["install", "--help"]),
        ("doctor help", vec!["doctor", "--help"]),
        ("permissions help", vec!["permissions", "--help"]),
        (
            "permissions status help",
            vec!["permissions", "status", "--help"],
        ),
        (
            "permissions request help",
            vec!["permissions", "request", "--help"],
        ),
        (
            "permissions open help",
            vec!["permissions", "open", "--help"],
        ),
        ("approvals help", vec!["approvals", "--help"]),
        ("approvals list help", vec!["approvals", "list", "--help"]),
        ("approvals add help", vec!["approvals", "add", "--help"]),
        (
            "approvals remove help",
            vec!["approvals", "remove", "--help"],
        ),
        ("approvals clear help", vec!["approvals", "clear", "--help"]),
        ("session help", vec!["session", "--help"]),
        ("session list help", vec!["session", "list", "--help"]),
        ("session current help", vec!["session", "current", "--help"]),
        ("session close help", vec!["session", "close", "--help"]),
        ("stream help", vec!["stream", "--help"]),
        ("stream enable help", vec!["stream", "enable", "--help"]),
        ("stream status help", vec!["stream", "status", "--help"]),
        ("stream disable help", vec!["stream", "disable", "--help"]),
        ("dashboard help", vec!["dashboard", "--help"]),
        ("dashboard start help", vec!["dashboard", "start", "--help"]),
        (
            "dashboard status help",
            vec!["dashboard", "status", "--help"],
        ),
        ("dashboard stop help", vec!["dashboard", "stop", "--help"]),
        ("config help", vec!["config", "--help"]),
        ("config path help", vec!["config", "path", "--help"]),
        ("config show help", vec!["config", "show", "--help"]),
        ("skills help", vec!["skills", "--help"]),
        ("skills list help", vec!["skills", "list", "--help"]),
        ("skills get help", vec!["skills", "get", "--help"]),
    ] {
        let output = run_cli(&args);
        assert!(
            output.status.success(),
            "{name} failed\nargs: {:?}\nstdout:\n{}\nstderr:\n{}",
            args,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("Usage:"),
            "{name} help output should include Usage"
        );
    }

    for (name, args) in [
        ("apps", vec!["apps", "--json"]),
        ("open", vec!["open", "TextEdit", "--json"]),
        ("activate", vec!["activate", "TextEdit", "--json"]),
        (
            "snapshot",
            vec!["snapshot", "--app", "TextEdit", "-i", "--json"],
        ),
        (
            "screenshot",
            vec!["screenshot", "target/e2e/shot.png", "--json"],
        ),
        (
            "screenshot annotate",
            vec![
                "screenshot",
                "--annotate",
                "target/e2e/annotated.png",
                "--json",
            ],
        ),
        ("click ref", vec!["click", "@e1", "--json"]),
        ("click coordinates", vec!["click", "10", "20", "--json"]),
        (
            "click options",
            vec![
                "click", "@e1", "--button", "right", "--count", "2", "--json",
            ],
        ),
        ("dblclick ref", vec!["dblclick", "@e1", "--json"]),
        ("rightclick ref", vec!["rightclick", "@e1", "--json"]),
        ("focus", vec!["focus", "@e1", "--json"]),
        ("fill", vec!["fill", "@e1", "hello", "--json"]),
        ("set-value", vec!["set-value", "@e1", "hello", "--json"]),
        ("type target", vec!["type", "@e1", "hello", "--json"]),
        ("keyboard type", vec!["keyboard", "type", "hello", "--json"]),
        ("press", vec!["press", "Command+L", "--json"]),
        ("keydown", vec!["keydown", "Shift", "--json"]),
        ("keyup", vec!["keyup", "Shift", "--json"]),
        ("scroll", vec!["scroll", "down", "1", "--json"]),
        (
            "scroll target",
            vec!["scroll", "@e1", "down", "0.5", "--json"],
        ),
        ("scrollintoview", vec!["scrollintoview", "@e1", "--json"]),
        (
            "drag coordinates",
            vec!["drag", "10", "20", "30", "40", "--json"],
        ),
        (
            "drag refs",
            vec!["drag", "@e1", "@e2", "--duration-ms", "100", "--json"],
        ),
        ("action", vec!["action", "@e1", "AXPress", "--json"]),
        ("actions", vec!["actions", "@e1", "--json"]),
        ("get text", vec!["get", "text", "@e1", "--json"]),
        ("get value", vec!["get", "value", "@e1", "--json"]),
        ("get attr", vec!["get", "attr", "@e1", "AXRole", "--json"]),
        ("get box", vec!["get", "box", "@e1", "--json"]),
        ("is enabled", vec!["is", "enabled", "@e1", "--json"]),
        ("is focused", vec!["is", "focused", "@e1", "--json"]),
        ("is visible", vec!["is", "visible", "@e1", "--json"]),
        ("mouse move", vec!["mouse", "move", "10", "20", "--json"]),
        ("mouse down", vec!["mouse", "down", "right", "--json"]),
        ("mouse up", vec!["mouse", "up", "right", "--json"]),
        ("mouse click", vec!["mouse", "click", "10", "20", "--json"]),
        ("mouse wheel", vec!["mouse", "wheel", "1", "0", "--json"]),
        ("batch string", vec!["batch", "doctor --json", "--json"]),
        (
            "batch json stdin flag",
            vec!["batch", "--json-stdin", "--json"],
        ),
        ("install", vec!["install", "--json"]),
        (
            "permissions status",
            vec!["permissions", "status", "--json"],
        ),
        (
            "permissions request",
            vec!["permissions", "request", "accessibility", "--json"],
        ),
        ("approvals list", vec!["approvals", "list", "--json"]),
        (
            "approvals add",
            vec![
                "approvals",
                "add",
                "com.apple.TextEdit",
                "--persist",
                "--json",
            ],
        ),
        (
            "approvals remove",
            vec!["approvals", "remove", "com.apple.TextEdit", "--json"],
        ),
        ("approvals clear", vec!["approvals", "clear", "--json"]),
        ("session list", vec!["session", "list", "--json"]),
        ("session current", vec!["session", "current", "--json"]),
        (
            "session close default",
            vec!["session", "close", "default", "--json"],
        ),
        (
            "stream enable",
            vec!["stream", "enable", "--port", "4850", "--json"],
        ),
        ("stream status", vec!["stream", "status", "--json"]),
        ("stream disable", vec!["stream", "disable", "--json"]),
        ("dashboard start", vec!["dashboard", "start", "--json"]),
        ("dashboard status", vec!["dashboard", "status", "--json"]),
        ("dashboard stop", vec!["dashboard", "stop", "--json"]),
        ("skills list", vec!["skills", "list", "--json"]),
        ("skills get", vec!["skills", "get", "core", "--json"]),
    ] {
        assert_not_implemented_contract(name, &args);
    }

    let config_path = assert_success_contract("config path", &["config", "path", "--json"]);
    assert!(
        config_path
            .pointer("/data/path")
            .and_then(Value::as_str)
            .is_some()
    );

    let config_show = assert_success_contract("config show", &["config", "show", "--json"]);
    assert!(
        config_show
            .pointer("/data/screenshotDir")
            .and_then(Value::as_str)
            .is_some()
    );
}

#[test]
fn cli_edge_cases_return_clear_errors_without_side_effects() {
    if skip_if_not_e2e("cli_edge_cases_return_clear_errors_without_side_effects") {
        return;
    }

    for (name, args, expected_stderr) in [
        ("missing open app", vec!["open", "--json"], "required"),
        (
            "invalid mouse button",
            vec!["mouse", "down", "sideways", "--json"],
            "invalid value",
        ),
        (
            "missing get attr name",
            vec!["get", "attr", "@e1", "--json"],
            "required",
        ),
        (
            "unknown command",
            vec!["definitely-not-a-command", "--json"],
            "unrecognized subcommand",
        ),
    ] {
        let output = run_cli(&args);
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
#[ignore = "future TextEdit flow requires implemented helper-backed open/snapshot/click/type commands"]
fn textedit_open_snapshot_click_type_flow() {
    if skip_if_not_e2e("textedit_open_snapshot_click_type_flow") {
        return;
    }

    // Future real workflow, intentionally not accepted as passing while commands return not_implemented:
    // 1. computer-use open TextEdit --json
    // 2. computer-use snapshot --app TextEdit -i --json
    // 3. find an editable ref in data.refs
    // 4. computer-use click @ref --json
    // 5. computer-use keyboard type "computer-use e2e smoke" --json
    // 6. computer-use snapshot --app TextEdit --json and assert editable/focused state or text.
    panic!("TextEdit E2E flow is defined but blocked until helper-backed commands are implemented");
}

#[test]
#[ignore = "future screenshot flow requires implemented helper-backed snapshot/screenshot commands and Screen Recording permission"]
fn screenshot_and_annotated_screenshot_flow() {
    if skip_if_not_e2e("screenshot_and_annotated_screenshot_flow") {
        return;
    }

    // Future real workflow, intentionally not accepted as passing while screenshot support is unimplemented:
    // 1. computer-use snapshot --app TextEdit -i --json
    // 2. computer-use screenshot --json
    // 3. computer-use screenshot --annotate --json
    // 4. assert output files exist under target/e2e with non-zero dimensions and matching refs.
    panic!(
        "Screenshot E2E flow is defined but blocked until helper-backed screenshot support is implemented"
    );
}
