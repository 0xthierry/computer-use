#![allow(dead_code)]

use assert_cmd::Command;
use serde_json::Value;
use std::fs::OpenOptions;
use std::sync::OnceLock;
use std::time::{Duration, SystemTime};
use std::{env, path::PathBuf, process::Command as ProcessCommand};

static HELPER_PATH: OnceLock<PathBuf> = OnceLock::new();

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
    HELPER_PATH.get_or_init(build_helper_once).clone()
}

pub fn run_cli(args: &[&str]) -> std::process::Output {
    let helper = build_helper();
    Command::cargo_bin("computer-use")
        .expect("computer-use binary exists")
        .current_dir(repo_root())
        .env("COMPUTER_USE_HELPER_BIN", helper)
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

pub fn assert_success_contract(name: &str, args: &[&str]) -> Value {
    let json = run_cli_json(args);
    assert_eq!(
        json.get("success").and_then(Value::as_bool),
        Some(true),
        "{name}: {json:#}"
    );
    json
}

pub fn assert_json_error_contract(name: &str, args: &[&str], code: &str) -> Value {
    let output = run_cli(args);
    assert!(
        !output.status.success(),
        "{name} should fail\nargs: {:?}\nstdout:\n{}\nstderr:\n{}",
        args,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let json = parse_stderr_json(args, &output);
    assert_eq!(json.get("success").and_then(Value::as_bool), Some(false));
    assert_eq!(
        json.pointer("/error/code").and_then(Value::as_str),
        Some(code)
    );
    json
}

pub struct AppUseGuard {
    app_name: &'static str,
    bundle_id: &'static str,
    was_running: bool,
    _lock: AppLock,
}

impl AppUseGuard {
    pub fn new(app_name: &'static str, bundle_id: &'static str) -> Self {
        let lock = AppLock::acquire(bundle_id);
        let was_running = app_running(bundle_id);
        Self {
            app_name,
            bundle_id,
            was_running,
            _lock: lock,
        }
    }

    pub fn was_running(&self) -> bool {
        self.was_running
    }
}

impl Drop for AppUseGuard {
    fn drop(&mut self) {
        if !self.was_running && app_running(self.bundle_id) {
            quit_test_started_app(self.app_name, self.bundle_id);
        }
    }
}

struct AppLock {
    path: PathBuf,
}

impl AppLock {
    fn acquire(bundle_id: &str) -> Self {
        let path = repo_root()
            .join("target/e2e")
            .join(format!("{}.lock", bundle_id.replace('.', "-")));
        std::fs::create_dir_all(path.parent().expect("lock parent exists"))
            .expect("creates e2e lock directory");
        for _ in 0..300 {
            remove_stale_lock(&path);
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(_) => return Self { path },
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(error) => panic!("failed to create app lock {}: {error}", path.display()),
            }
        }
        panic!("timed out waiting for app lock {}", path.display());
    }
}

impl Drop for AppLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn app_running(bundle_id: &str) -> bool {
    let helper = build_helper();
    let output = ProcessCommand::new(&helper)
        .arg("list_apps")
        .output()
        .unwrap_or_else(|error| panic!("failed to run {} list_apps: {error}", helper.display()));
    assert!(
        output.status.success(),
        "helper list_apps failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let json: Value = serde_json::from_slice(&output.stdout).expect("helper list_apps emits JSON");
    json.pointer("/data/apps")
        .and_then(Value::as_array)
        .is_some_and(|apps| {
            apps.iter().any(|app| {
                app.get("bundleId").and_then(Value::as_str) == Some(bundle_id)
                    && app.get("running").and_then(Value::as_bool).unwrap_or(false)
            })
        })
}

fn quit_test_started_app(app_name: &str, bundle_id: &str) {
    eprintln!("cleaning up test-started app {app_name} ({bundle_id})");
    let _ = ProcessCommand::new("pkill")
        .args(["-TERM", "-x", app_name])
        .status();
    for _ in 0..50 {
        if !app_running(bundle_id) {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = ProcessCommand::new("pkill")
        .args(["-KILL", "-x", app_name])
        .status();
}

fn remove_stale_lock(path: &PathBuf) {
    let Ok(metadata) = std::fs::metadata(path) else {
        return;
    };
    let Ok(modified) = metadata.modified() else {
        return;
    };
    if SystemTime::now()
        .duration_since(modified)
        .is_ok_and(|age| age > Duration::from_secs(120))
    {
        let _ = std::fs::remove_file(path);
    }
}

fn build_helper_once() -> PathBuf {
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
