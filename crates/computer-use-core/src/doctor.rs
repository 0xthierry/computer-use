use serde::{Deserialize, Serialize};
use std::{path::Path, process::Command};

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
        Self {
            name: name.into(),
            status: DoctorStatus::Ok,
            message: message.into(),
            recovery: None,
        }
    }

    fn warning(
        name: impl Into<String>,
        message: impl Into<String>,
        recovery: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            status: DoctorStatus::Warning,
            message: message.into(),
            recovery: Some(recovery.into()),
        }
    }

    fn failed(
        name: impl Into<String>,
        message: impl Into<String>,
        recovery: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            status: DoctorStatus::Failed,
            message: message.into(),
            recovery: Some(recovery.into()),
        }
    }

    fn not_checked(
        name: impl Into<String>,
        message: impl Into<String>,
        recovery: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            status: DoctorStatus::NotChecked,
            message: message.into(),
            recovery: Some(recovery.into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoctorReport {
    pub checks: Vec<DoctorCheck>,
}

impl DoctorReport {
    pub fn worst_status(&self) -> DoctorStatus {
        if self
            .checks
            .iter()
            .any(|check| check.status == DoctorStatus::Failed)
        {
            DoctorStatus::Failed
        } else if self
            .checks
            .iter()
            .any(|check| check.status == DoctorStatus::Warning)
        {
            DoctorStatus::Warning
        } else if self
            .checks
            .iter()
            .any(|check| check.status == DoctorStatus::NotChecked)
        {
            DoctorStatus::NotChecked
        } else {
            DoctorStatus::Ok
        }
    }
}

pub fn run_doctor(config: &ComputerUseConfig) -> DoctorReport {
    let checks = vec![
        macos_version_check(),
        path_parent_check("screenshot_dir", &config.screenshot_dir),
        helper_check(config),
        DoctorCheck::not_checked(
            "accessibility_permission",
            "Accessibility permission requires the Swift helper implementation.",
            "Build/install the helper, then run `computer-use permissions status`.",
        ),
        DoctorCheck::not_checked(
            "screen_recording_permission",
            "Screen Recording permission requires the Swift helper implementation.",
            "Build/install the helper, then run `computer-use permissions status`.",
        ),
        DoctorCheck::warning(
            "daemon",
            "The daemon protocol is defined, but the daemon is not implemented yet.",
            "Continue with the daemon/helper implementation phase before expecting app control commands to work.",
        ),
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
        Ok(output) if output.status.success() => {
            let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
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

fn major_version(version: &str) -> Option<u64> {
    version.split('.').next()?.parse().ok()
}

fn path_parent_check(name: &str, path: &Path) -> DoctorCheck {
    let parent = path.parent().unwrap_or(path);
    if parent.exists() {
        DoctorCheck::ok(name, format!("{} is usable", parent.display()))
    } else {
        DoctorCheck::warning(
            name,
            format!("{} does not exist yet", parent.display()),
            "Create the directory or choose a writable screenshot directory in config.",
        )
    }
}

fn helper_check(config: &ComputerUseConfig) -> DoctorCheck {
    if config.helper_path.exists() {
        DoctorCheck::ok(
            "helper_app",
            format!("found {}", config.helper_path.display()),
        )
    } else {
        DoctorCheck::warning(
            "helper_app",
            format!("{} is not installed", config.helper_path.display()),
            "Run `computer-use install` after the helper bundle target is implemented.",
        )
    }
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
