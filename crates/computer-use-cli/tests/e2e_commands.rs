mod common;

use common::{
    AppUseGuard, assert_json_error_contract, assert_success_contract, run_cli, skip_if_not_e2e,
};
use serde_json::Value;

type Case = (&'static str, &'static [&'static str]);

const HELP_CASES: &[Case] = &[
    ("root help", &["--help"]),
    ("apps help", &["apps", "--help"]),
    ("open help", &["open", "--help"]),
    ("snapshot help", &["snapshot", "--help"]),
    ("click help", &["click", "--help"]),
    ("keyboard help", &["keyboard", "--help"]),
    ("get help", &["get", "--help"]),
    ("mouse help", &["mouse", "--help"]),
    ("wait help", &["wait", "--help"]),
    ("approvals help", &["approvals", "--help"]),
    ("session help", &["session", "--help"]),
    ("skills help", &["skills", "--help"]),
];

const SAFE_SUCCESS_CASES: &[Case] = &[
    ("apps", &["apps", "--json"]),
    ("permissions status", &["permissions", "status", "--json"]),
    ("approvals list", &["approvals", "list", "--json"]),
    (
        "approvals add",
        &[
            "approvals",
            "add",
            "com.apple.TextEdit",
            "--session-approval",
            "--json",
        ],
    ),
    (
        "approvals remove",
        &["approvals", "remove", "com.apple.TextEdit", "--json"],
    ),
    ("session list", &["session", "list", "--json"]),
    ("session current", &["session", "current", "--json"]),
    ("skills list", &["skills", "list", "--json"]),
    ("skills get", &["skills", "get", "core", "--json"]),
    ("wait seconds", &["wait", "--seconds", "0", "--json"]),
    (
        "batch string",
        &["batch", "config path", "skills list", "--json"],
    ),
];

const STALE_REF_CASES: &[Case] = &[
    ("click stale ref", &["click", "@e999", "--json"]),
    ("dblclick stale ref", &["dblclick", "@e999", "--json"]),
    ("rightclick stale ref", &["rightclick", "@e999", "--json"]),
    ("focus stale ref", &["focus", "@e999", "--json"]),
    ("fill stale ref", &["fill", "@e999", "hello", "--json"]),
    (
        "set-value stale ref",
        &["set-value", "@e999", "hello", "--json"],
    ),
    ("type stale ref", &["type", "@e999", "hello", "--json"]),
    (
        "scroll stale ref",
        &["scroll", "@e999", "down", "0.5", "--json"],
    ),
    (
        "scrollintoview stale ref",
        &["scrollintoview", "@e999", "--json"],
    ),
    ("drag stale refs", &["drag", "@e998", "@e999", "--json"]),
    (
        "action stale ref",
        &["action", "@e999", "AXPress", "--json"],
    ),
    ("actions stale ref", &["actions", "@e999", "--json"]),
    ("get text stale ref", &["get", "text", "@e999", "--json"]),
    (
        "is enabled stale ref",
        &["is", "enabled", "@e999", "--json"],
    ),
];

const OPTIONAL_NOT_IMPLEMENTED: &[Case] = &[
    ("stream status", &["stream", "status", "--json"]),
    ("dashboard status", &["dashboard", "status", "--json"]),
];

const APP_NOT_FOUND_CASES: &[Case] = &[(
    "open missing app",
    &[
        "open",
        "definitely-not-installed-computer-use-app",
        "--json",
    ],
)];

#[test]
fn command_help_and_safe_json_contracts() {
    if skip_if_not_e2e("command_help_and_safe_json_contracts") {
        return;
    }

    for (name, args) in HELP_CASES {
        assert_help(name, args);
    }
    for (name, args) in SAFE_SUCCESS_CASES {
        assert_success_contract(name, args);
    }
    assert_config_contracts();
}

#[test]
fn app_open_snapshot_and_stale_ref_contracts() {
    if skip_if_not_e2e("app_open_snapshot_and_stale_ref_contracts") {
        return;
    }

    let _textedit = AppUseGuard::new("TextEdit", "com.apple.TextEdit");
    assert_success_contract("open", &["open", "TextEdit", "--json"]);
    assert_success_contract("activate", &["activate", "TextEdit", "--json"]);
    if accessibility_enabled() {
        let snapshot = assert_success_contract(
            "snapshot",
            &["snapshot", "--app", "TextEdit", "-i", "--json"],
        );
        assert!(
            snapshot
                .pointer("/data/refs")
                .and_then(Value::as_object)
                .is_some_and(|refs| !refs.is_empty())
        );
    }
    assert_success_contract("session close", &["session", "close", "contract", "--json"]);

    let _ = assert_success_contract(
        "session close all",
        &["session", "close", "--all", "--json"],
    );
    for (name, args) in STALE_REF_CASES {
        assert_json_error_contract(name, args, "stale_ref");
    }
    for (name, args) in APP_NOT_FOUND_CASES {
        let error = assert_json_error_contract(name, args, "app_not_found");
        assert!(
            error
                .pointer("/error/suggestions")
                .and_then(Value::as_array)
                .is_some(),
            "app_not_found should include suggestions array: {error:#}"
        );
    }
}

#[test]
fn optional_features_have_clean_error_contracts() {
    if skip_if_not_e2e("optional_features_have_clean_error_contracts") {
        return;
    }

    for (name, args) in OPTIONAL_NOT_IMPLEMENTED {
        assert_json_error_contract(name, args, "not_implemented");
    }
}

fn assert_help(name: &str, args: &[&str]) {
    let output = run_cli(args);
    assert!(
        output.status.success(),
        "{name} failed\nargs: {:?}\nstdout:\n{}\nstderr:\n{}",
        args,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("Usage:"));
}

fn assert_config_contracts() {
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

fn accessibility_enabled() -> bool {
    let status =
        assert_success_contract("permissions status", &["permissions", "status", "--json"]);
    let enabled = status
        .pointer("/data/accessibilityTrusted")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !enabled {
        eprintln!("skipping snapshot contract: Accessibility permission is not granted");
    }
    enabled
}
