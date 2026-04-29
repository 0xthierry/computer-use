mod common;

use common::{assert_not_implemented_contract, assert_success_contract, run_cli, skip_if_not_e2e};
use serde_json::Value;

type Case = (&'static str, &'static [&'static str]);

const ROOT_HELP: &[Case] = &[
    ("root help", &["--help"]),
    ("apps help", &["apps", "--help"]),
    ("open help", &["open", "--help"]),
    ("activate help", &["activate", "--help"]),
    ("snapshot help", &["snapshot", "--help"]),
    ("screenshot help", &["screenshot", "--help"]),
    ("click help", &["click", "--help"]),
    ("dblclick help", &["dblclick", "--help"]),
    ("rightclick help", &["rightclick", "--help"]),
    ("focus help", &["focus", "--help"]),
    ("fill help", &["fill", "--help"]),
    ("set-value help", &["set-value", "--help"]),
    ("type help", &["type", "--help"]),
    ("keyboard help", &["keyboard", "--help"]),
    ("keyboard type help", &["keyboard", "type", "--help"]),
    ("press help", &["press", "--help"]),
    ("keydown help", &["keydown", "--help"]),
    ("keyup help", &["keyup", "--help"]),
    ("scroll help", &["scroll", "--help"]),
    ("scrollintoview help", &["scrollintoview", "--help"]),
    ("drag help", &["drag", "--help"]),
    ("action help", &["action", "--help"]),
    ("actions help", &["actions", "--help"]),
];

const NESTED_HELP: &[Case] = &[
    ("get help", &["get", "--help"]),
    ("get text help", &["get", "text", "--help"]),
    ("get value help", &["get", "value", "--help"]),
    ("get attr help", &["get", "attr", "--help"]),
    ("get box help", &["get", "box", "--help"]),
    ("is help", &["is", "--help"]),
    ("is enabled help", &["is", "enabled", "--help"]),
    ("is focused help", &["is", "focused", "--help"]),
    ("is visible help", &["is", "visible", "--help"]),
    ("mouse help", &["mouse", "--help"]),
    ("mouse move help", &["mouse", "move", "--help"]),
    ("mouse down help", &["mouse", "down", "--help"]),
    ("mouse up help", &["mouse", "up", "--help"]),
    ("mouse click help", &["mouse", "click", "--help"]),
    ("mouse wheel help", &["mouse", "wheel", "--help"]),
    ("batch help", &["batch", "--help"]),
    ("install help", &["install", "--help"]),
    ("doctor help", &["doctor", "--help"]),
    ("permissions help", &["permissions", "--help"]),
    (
        "permissions status help",
        &["permissions", "status", "--help"],
    ),
    (
        "permissions request help",
        &["permissions", "request", "--help"],
    ),
    ("permissions open help", &["permissions", "open", "--help"]),
];

const MANAGEMENT_HELP: &[Case] = &[
    ("approvals help", &["approvals", "--help"]),
    ("approvals list help", &["approvals", "list", "--help"]),
    ("approvals add help", &["approvals", "add", "--help"]),
    ("approvals remove help", &["approvals", "remove", "--help"]),
    ("approvals clear help", &["approvals", "clear", "--help"]),
    ("session help", &["session", "--help"]),
    ("session list help", &["session", "list", "--help"]),
    ("session current help", &["session", "current", "--help"]),
    ("session close help", &["session", "close", "--help"]),
    ("stream help", &["stream", "--help"]),
    ("stream enable help", &["stream", "enable", "--help"]),
    ("stream status help", &["stream", "status", "--help"]),
    ("stream disable help", &["stream", "disable", "--help"]),
    ("dashboard help", &["dashboard", "--help"]),
    ("dashboard start help", &["dashboard", "start", "--help"]),
    ("dashboard status help", &["dashboard", "status", "--help"]),
    ("dashboard stop help", &["dashboard", "stop", "--help"]),
    ("config help", &["config", "--help"]),
    ("config path help", &["config", "path", "--help"]),
    ("config show help", &["config", "show", "--help"]),
    ("skills help", &["skills", "--help"]),
    ("skills list help", &["skills", "list", "--help"]),
    ("skills get help", &["skills", "get", "--help"]),
];

const APP_ACTION_COMMANDS: &[Case] = &[
    ("apps", &["apps", "--json"]),
    ("open", &["open", "TextEdit", "--json"]),
    ("activate", &["activate", "TextEdit", "--json"]),
    (
        "snapshot",
        &["snapshot", "--app", "TextEdit", "-i", "--json"],
    ),
    (
        "screenshot",
        &["screenshot", "target/e2e/shot.png", "--json"],
    ),
    (
        "screenshot annotate",
        &[
            "screenshot",
            "--annotate",
            "target/e2e/annotated.png",
            "--json",
        ],
    ),
    ("click ref", &["click", "@e1", "--json"]),
    ("click coordinates", &["click", "10", "20", "--json"]),
    (
        "click options",
        &[
            "click", "@e1", "--button", "right", "--count", "2", "--json",
        ],
    ),
    ("dblclick ref", &["dblclick", "@e1", "--json"]),
    ("rightclick ref", &["rightclick", "@e1", "--json"]),
    ("focus", &["focus", "@e1", "--json"]),
    ("fill", &["fill", "@e1", "hello", "--json"]),
    ("set-value", &["set-value", "@e1", "hello", "--json"]),
    ("type target", &["type", "@e1", "hello", "--json"]),
    ("keyboard type", &["keyboard", "type", "hello", "--json"]),
    ("press", &["press", "Command+L", "--json"]),
    ("keydown", &["keydown", "Shift", "--json"]),
    ("keyup", &["keyup", "Shift", "--json"]),
    ("scroll", &["scroll", "down", "1", "--json"]),
    ("scroll target", &["scroll", "@e1", "down", "0.5", "--json"]),
    ("scrollintoview", &["scrollintoview", "@e1", "--json"]),
];

const OTHER_NOT_IMPLEMENTED: &[Case] = &[
    (
        "drag coordinates",
        &["drag", "10", "20", "30", "40", "--json"],
    ),
    (
        "drag refs",
        &["drag", "@e1", "@e2", "--duration-ms", "100", "--json"],
    ),
    ("action", &["action", "@e1", "AXPress", "--json"]),
    ("actions", &["actions", "@e1", "--json"]),
    ("get text", &["get", "text", "@e1", "--json"]),
    ("get value", &["get", "value", "@e1", "--json"]),
    ("get attr", &["get", "attr", "@e1", "AXRole", "--json"]),
    ("get box", &["get", "box", "@e1", "--json"]),
    ("is enabled", &["is", "enabled", "@e1", "--json"]),
    ("is focused", &["is", "focused", "@e1", "--json"]),
    ("is visible", &["is", "visible", "@e1", "--json"]),
    ("mouse move", &["mouse", "move", "10", "20", "--json"]),
    ("mouse down", &["mouse", "down", "right", "--json"]),
    ("mouse up", &["mouse", "up", "right", "--json"]),
    ("mouse click", &["mouse", "click", "10", "20", "--json"]),
    ("mouse wheel", &["mouse", "wheel", "1", "0", "--json"]),
    ("batch string", &["batch", "doctor --json", "--json"]),
    (
        "batch json stdin flag",
        &["batch", "--json-stdin", "--json"],
    ),
    ("install", &["install", "--json"]),
    ("permissions status", &["permissions", "status", "--json"]),
    (
        "permissions request",
        &["permissions", "request", "accessibility", "--json"],
    ),
    ("approvals list", &["approvals", "list", "--json"]),
    (
        "approvals add",
        &[
            "approvals",
            "add",
            "com.apple.TextEdit",
            "--persist",
            "--json",
        ],
    ),
    (
        "approvals remove",
        &["approvals", "remove", "com.apple.TextEdit", "--json"],
    ),
    ("approvals clear", &["approvals", "clear", "--json"]),
    ("session list", &["session", "list", "--json"]),
    ("session current", &["session", "current", "--json"]),
    (
        "session close default",
        &["session", "close", "default", "--json"],
    ),
    (
        "stream enable",
        &["stream", "enable", "--port", "4850", "--json"],
    ),
    ("stream status", &["stream", "status", "--json"]),
    ("stream disable", &["stream", "disable", "--json"]),
    ("dashboard start", &["dashboard", "start", "--json"]),
    ("dashboard status", &["dashboard", "status", "--json"]),
    ("dashboard stop", &["dashboard", "stop", "--json"]),
    ("skills list", &["skills", "list", "--json"]),
    ("skills get", &["skills", "get", "core", "--json"]),
];

#[test]
fn every_current_cli_command_has_gated_e2e_contract_coverage() {
    if skip_if_not_e2e("every_current_cli_command_has_gated_e2e_contract_coverage") {
        return;
    }

    for group in [ROOT_HELP, NESTED_HELP, MANAGEMENT_HELP] {
        assert_help_cases(group);
    }
    for group in [APP_ACTION_COMMANDS, OTHER_NOT_IMPLEMENTED] {
        assert_not_implemented_cases(group);
    }
    assert_config_contracts();
}

fn assert_help_cases(cases: &[Case]) {
    for (name, args) in cases {
        let output = run_cli(args);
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
}

fn assert_not_implemented_cases(cases: &[Case]) {
    for (name, args) in cases {
        assert_not_implemented_contract(name, args);
    }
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
