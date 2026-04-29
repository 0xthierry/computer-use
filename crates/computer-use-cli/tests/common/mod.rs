#![allow(dead_code)]

use assert_cmd::Command;
use serde_json::Value;
use std::{env, path::PathBuf, process::Command as ProcessCommand};

pub fn skip_if_not_e2e(test_name: &str) -> bool {
    if env::var("COMPUTER_USE_E2E").is_ok_and(|value| value == "1") {
        false
    } else {
        eprintln!("skipping {test_name}: set COMPUTER_USE_E2E=1 to run gated E2E tests");
        true
    }
}

pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.parent())
        .expect("computer-use-cli lives below crates/")
        .to_path_buf()
}

pub fn build_helper() -> PathBuf {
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

pub fn run_cli(args: &[&str]) -> std::process::Output {
    Command::cargo_bin("computer-use")
        .expect("computer-use binary exists")
        .args(args)
        .output()
        .expect("computer-use command runs")
}

pub fn run_cli_json(args: &[&str]) -> Value {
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

pub fn parse_stdout_json(args: &[&str], output: &std::process::Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "failed to parse JSON stdout for computer-use {:?}: {error}\nstdout:\n{}",
            args,
            String::from_utf8_lossy(&output.stdout)
        )
    })
}

pub fn parse_stderr_json(args: &[&str], output: &std::process::Output) -> Value {
    serde_json::from_slice(&output.stderr).unwrap_or_else(|error| {
        panic!(
            "failed to parse JSON stderr for computer-use {:?}: {error}\nstderr:\n{}",
            args,
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

pub fn assert_not_implemented_contract(name: &str, args: &[&str]) {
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

pub fn assert_success_contract(name: &str, args: &[&str]) -> Value {
    let json = run_cli_json(args);
    assert_eq!(
        json.get("success").and_then(Value::as_bool),
        Some(true),
        "{name}: {json:#}"
    );
    json
}
