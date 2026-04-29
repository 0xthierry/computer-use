use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, path::Path, process::Command};

use crate::config::ComputerUseConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DoctorStatus {
    Ok,
    Warning,
    Failed,
    NotChecked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoctorCheck {
    pub name: String,
    pub status: DoctorStatus,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery: Option<String>,
}

impl DoctorCheck {
    fn ok(name: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(name, DoctorStatus::Ok, message, None::<String>)
    }

    fn warning(
        name: impl Into<String>,
        message: impl Into<String>,
        recovery: impl Into<String>,
    ) -> Self {
        Self::new(name, DoctorStatus::Warning, message, Some(recovery.into()))
    }

    fn failed(
        name: impl Into<String>,
        message: impl Into<String>,
        recovery: impl Into<String>,
    ) -> Self {
        Self::new(name, DoctorStatus::Failed, message, Some(recovery.into()))
    }

    fn not_checked(
        name: impl Into<String>,
        message: impl Into<String>,
        recovery: impl Into<String>,
    ) -> Self {
        Self::new(
            name,
            DoctorStatus::NotChecked,
            message,
            Some(recovery.into()),
        )
    }

    fn new(
        name: impl Into<String>,
        status: DoctorStatus,
        message: impl Into<String>,
        recovery: Option<String>,
    ) -> Self {
        Self {
            name: name.into(),
            status,
            message: message.into(),
            recovery,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoctorReport {
    pub checks: Vec<DoctorCheck>,
}

impl DoctorReport {
    pub fn worst_status(&self) -> DoctorStatus {
        for status in [
            DoctorStatus::Failed,
            DoctorStatus::Warning,
            DoctorStatus::NotChecked,
        ] {
            if self.checks.iter().any(|check| check.status == status) {
                return status;
            }
        }
        DoctorStatus::Ok
    }
}

pub fn run_doctor(config: &ComputerUseConfig) -> DoctorReport {
    let helper = config.resolve_helper_executable();
    let permission = helper.as_ref().and_then(|path| helper_status(path).ok());
    let checks = vec![
        macos_version_check(),
        writable_directory_check("screenshot_dir", &config.screenshot_dir),
        helper_check(config, helper.as_deref()),
        accessibility_check(permission.as_ref()),
        screen_recording_check(permission.as_ref()),
        daemon_check(&config.daemon_socket),
        app_enumeration_check(helper.as_deref()),
    ];
    DoctorReport { checks }
}

fn macos_version_check() -> DoctorCheck {
    if !cfg!(target_os = "macos") {
        return DoctorCheck::failed(
            "macos_version",
            "computer-use currently targets macOS 15 or newer.",
            "Run on macOS 15+.",
        );
    }
    match Command::new("sw_vers").arg("-productVersion").output() {
        Ok(output) if output.status.success() => version_check(&output.stdout),
        Ok(output) => DoctorCheck::failed(
            "macos_version",
            format!("sw_vers failed with status {}", output.status),
            "Ensure macOS command-line tools are available.",
        ),
        Err(error) => DoctorCheck::failed(
            "macos_version",
            format!("failed to run sw_vers: {error}"),
            "Ensure macOS command-line tools are available.",
        ),
    }
}

fn version_check(stdout: &[u8]) -> DoctorCheck {
    let version = String::from_utf8_lossy(stdout).trim().to_string();
    if major_version(&version).is_some_and(|major| major >= 15) {
        DoctorCheck::ok("macos_version", format!("macOS {version}"))
    } else {
        DoctorCheck::failed(
            "macos_version",
            format!("macOS {version}; macOS 15+ is required"),
            "Upgrade to macOS 15 or newer.",
        )
    }
}

fn major_version(version: &str) -> Option<u64> {
    version.split('.').next()?.parse().ok()
}

fn writable_directory_check(name: &str, path: &Path) -> DoctorCheck {
    if let Err(error) = fs::create_dir_all(path) {
        return DoctorCheck::warning(
            name,
            format!("{} is not writable: {error}", path.display()),
            "Create the directory or choose a writable screenshot directory in config.",
        );
    }
    let probe = path.join(".computer-use-write-test");
    match fs::write(&probe, b"ok").and_then(|()| fs::remove_file(&probe)) {
        Ok(()) => DoctorCheck::ok(name, format!("{} is writable", path.display())),
        Err(error) => DoctorCheck::warning(
            name,
            format!("{} is not writable: {error}", path.display()),
            "Fix permissions or choose another screenshot directory.",
        ),
    }
}

fn helper_check(config: &ComputerUseConfig, helper: Option<&Path>) -> DoctorCheck {
    if let Some(path) = helper {
        DoctorCheck::ok("helper_app", format!("found {}", path.display()))
    } else {
        DoctorCheck::warning(
            "helper_app",
            format!("{} is not installed", config.helper_path.display()),
            "Run `computer-use install` or scripts/build-helper-swiftc.sh for development.",
        )
    }
}

fn accessibility_check(permission: Option<&Value>) -> DoctorCheck {
    match permission.and_then(|value| value.pointer("/data/accessibilityTrusted")) {
        Some(Value::Bool(true)) => {
            DoctorCheck::ok("accessibility_permission", "Accessibility is granted")
        }
        Some(Value::Bool(false)) => DoctorCheck::warning(
            "accessibility_permission",
            "Accessibility is not granted for the helper/invoking binary.",
            "Run `computer-use permissions open accessibility` and enable the helper.",
        ),
        _ => DoctorCheck::not_checked(
            "accessibility_permission",
            "Accessibility status could not be read from the helper.",
            "Build the helper, then run `computer-use permissions status`.",
        ),
    }
}

fn screen_recording_check(permission: Option<&Value>) -> DoctorCheck {
    match permission.and_then(|value| value.pointer("/data/screenCapturePreflight")) {
        Some(Value::Bool(true)) => {
            DoctorCheck::ok("screen_recording_permission", "Screen Recording is granted")
        }
        Some(Value::Bool(false)) => DoctorCheck::warning(
            "screen_recording_permission",
            "Screen Recording is not granted for the helper/invoking binary.",
            "Run `computer-use permissions open screen-recording` and enable the helper.",
        ),
        _ => DoctorCheck::not_checked(
            "screen_recording_permission",
            "Screen Recording status could not be read from the helper.",
            "Build the helper, then run `computer-use permissions status`.",
        ),
    }
}

fn daemon_check(socket: &Path) -> DoctorCheck {
    if !socket.exists() {
        return DoctorCheck::warning(
            "daemon",
            format!("daemon socket {} is not present", socket.display()),
            "The CLI will start the daemon on demand.",
        );
    }
    match daemon_socket_connects(socket) {
        true => DoctorCheck::ok(
            "daemon",
            format!("socket is accepting connections at {}", socket.display()),
        ),
        false => DoctorCheck::warning(
            "daemon",
            format!("stale daemon socket exists at {}", socket.display()),
            "Remove the stale socket or run a command so the CLI can restart the daemon.",
        ),
    }
}

#[cfg(unix)]
fn daemon_socket_connects(socket: &Path) -> bool {
    std::os::unix::net::UnixStream::connect(socket).is_ok()
}

#[cfg(not(unix))]
fn daemon_socket_connects(_socket: &Path) -> bool {
    false
}

fn app_enumeration_check(helper: Option<&Path>) -> DoctorCheck {
    let Some(helper) = helper else {
        return DoctorCheck::not_checked(
            "app_enumeration",
            "helper is not available for app enumeration smoke test.",
            "Build or install the helper.",
        );
    };
    match run_helper_json(helper, "list_apps") {
        Ok(value) => app_count_check(value),
        Err(message) => DoctorCheck::warning(
            "app_enumeration",
            message,
            "Run scripts/build-helper-swiftc.sh and retry doctor.",
        ),
    }
}

fn app_count_check(value: Value) -> DoctorCheck {
    let count = value
        .pointer("/data/apps")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    if count == 0 {
        DoctorCheck::warning(
            "app_enumeration",
            "helper returned zero running apps",
            "Check Accessibility/helper runtime configuration.",
        )
    } else {
        DoctorCheck::ok("app_enumeration", format!("helper listed {count} apps"))
    }
}

fn helper_status(helper: &Path) -> Result<Value, String> {
    run_helper_json(helper, "status")
}

fn run_helper_json(helper: &Path, arg: &str) -> Result<Value, String> {
    let output = Command::new(helper)
        .arg(arg)
        .output()
        .map_err(|error| format!("failed to run {} {arg}: {error}", helper.display()))?;
    if !output.status.success() {
        return Err(format!(
            "{} {arg} exited with {}",
            helper.display(),
            output.status
        ));
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("failed to parse helper {arg} JSON: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_major_version() {
        assert_eq!(major_version("15.0"), Some(15));
        assert_eq!(major_version("26.4.1"), Some(26));
        assert_eq!(major_version(""), None);
    }

    #[test]
    fn worst_status_uses_failure_warning_not_checked_ok_precedence() {
        let ok = DoctorCheck::ok("ok", "ok");
        let not_checked = DoctorCheck::not_checked("not_checked", "not checked", "recover");
        let warning = DoctorCheck::warning("warning", "warning", "recover");
        let failed = DoctorCheck::failed("failed", "failed", "recover");

        assert_eq!(
            DoctorReport {
                checks: vec![ok.clone()]
            }
            .worst_status(),
            DoctorStatus::Ok
        );
        assert_eq!(
            DoctorReport {
                checks: vec![ok.clone(), not_checked.clone()]
            }
            .worst_status(),
            DoctorStatus::NotChecked
        );
        assert_eq!(
            DoctorReport {
                checks: vec![ok.clone(), not_checked, warning.clone()]
            }
            .worst_status(),
            DoctorStatus::Warning
        );
        assert_eq!(
            DoctorReport {
                checks: vec![ok, warning, failed]
            }
            .worst_status(),
            DoctorStatus::Failed
        );
    }
}
