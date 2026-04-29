use assert_cmd::Command;
use predicates::prelude::*;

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
fn helper_backed_commands_are_explicitly_not_implemented() {
    let mut cmd = Command::cargo_bin("computer-use").expect("binary exists");
    cmd.args(["apps", "--json"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("not_implemented"))
        .stderr(predicate::str::contains("daemon/helper execution path"));
}

#[test]
fn config_show_json_returns_standard_success_response() {
    let mut cmd = Command::cargo_bin("computer-use").expect("binary exists");
    cmd.args(["config", "show", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"success\": true"))
        .stdout(predicate::str::contains("screenshotDir"));
}
