use serde::{Deserialize, Serialize};
use std::{env, fs, path::PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to read config {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("failed to parse config {path}: {source}")]
    Parse {
        path: PathBuf,
        source: serde_json::Error,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ComputerUseConfig {
    pub screenshot_dir: PathBuf,
    pub annotate: bool,
    pub max_output: usize,
    pub allowed_apps: Vec<String>,
    pub denied_apps: Vec<String>,
    pub confirm_actions: Vec<String>,
    pub default_timeout_ms: u64,
    pub idle_timeout_ms: u64,
    pub ref_expiry_ms: u64,
    pub helper_path: PathBuf,
    pub daemon_socket: PathBuf,
}

impl Default for ComputerUseConfig {
    fn default() -> Self {
        let home = home_dir().unwrap_or_else(|| PathBuf::from("."));
        Self {
            screenshot_dir: env::temp_dir().join("computer-use"),
            annotate: false,
            max_output: 50_000,
            allowed_apps: Vec::new(),
            denied_apps: Vec::new(),
            confirm_actions: default_confirm_actions(),
            default_timeout_ms: 25_000,
            idle_timeout_ms: 300_000,
            ref_expiry_ms: 30_000,
            helper_path: home
                .join("Library/Application Support/computer-use/Computer Use Helper.app"),
            daemon_socket: env::temp_dir().join("computer-use/default.sock"),
        }
    }
}

impl ComputerUseConfig {
    pub fn default_path() -> PathBuf {
        home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".computer-use/config.json")
    }

    pub fn approvals_path() -> PathBuf {
        home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".computer-use/approvals.json")
    }

    pub fn project_path() -> PathBuf {
        PathBuf::from("computer-use.json")
    }

    pub fn load(custom_path: Option<PathBuf>) -> Result<Self, ConfigError> {
        let mut config = Self::default();
        for path in config_paths(custom_path) {
            if path.exists() {
                let contents = fs::read_to_string(&path).map_err(|source| ConfigError::Read {
                    path: path.clone(),
                    source,
                })?;
                let overlay =
                    serde_json::from_str::<ConfigOverlay>(&contents).map_err(|source| {
                        ConfigError::Parse {
                            path: path.clone(),
                            source,
                        }
                    })?;
                config.apply_overlay(overlay);
            }
        }
        config.apply_env();
        Ok(config)
    }

    pub fn helper_executable_candidates(&self) -> Vec<PathBuf> {
        let mut candidates = Vec::new();
        if let Ok(value) = env::var("COMPUTER_USE_HELPER_BIN") {
            candidates.push(PathBuf::from(value));
        }
        candidates.extend(helper_path_candidates(&self.helper_path));
        if let Ok(current_dir) = env::current_dir() {
            candidates.push(current_dir.join("target/helper/ComputerUseHelper"));
        }
        candidates
    }

    pub fn resolve_helper_executable(&self) -> Option<PathBuf> {
        self.helper_executable_candidates()
            .into_iter()
            .find(|path| path.is_file())
    }

    fn apply_overlay(&mut self, overlay: ConfigOverlay) {
        if let Some(value) = overlay.screenshot_dir {
            self.screenshot_dir = value;
        }
        if let Some(value) = overlay.annotate {
            self.annotate = value;
        }
        if let Some(value) = overlay.max_output {
            self.max_output = value;
        }
        if let Some(value) = overlay.allowed_apps {
            self.allowed_apps = value;
        }
        if let Some(value) = overlay.denied_apps {
            self.denied_apps = value;
        }
        if let Some(value) = overlay.confirm_actions {
            self.confirm_actions = value;
        }
        if let Some(value) = overlay.default_timeout_ms {
            self.default_timeout_ms = value;
        }
        if let Some(value) = overlay.idle_timeout_ms {
            self.idle_timeout_ms = value;
        }
        if let Some(value) = overlay.ref_expiry_ms {
            self.ref_expiry_ms = value;
        }
        if let Some(value) = overlay.helper_path {
            self.helper_path = value;
        }
        if let Some(value) = overlay.daemon_socket {
            self.daemon_socket = value;
        }
    }

    fn apply_env(&mut self) {
        apply_path_env("COMPUTER_USE_SCREENSHOT_DIR", &mut self.screenshot_dir);
        apply_bool_env("COMPUTER_USE_ANNOTATE", &mut self.annotate);
        apply_usize_env("COMPUTER_USE_MAX_OUTPUT", &mut self.max_output);
        apply_vec_env("COMPUTER_USE_ALLOWED_APPS", &mut self.allowed_apps);
        apply_vec_env("COMPUTER_USE_DENIED_APPS", &mut self.denied_apps);
        apply_vec_env("COMPUTER_USE_CONFIRM_ACTIONS", &mut self.confirm_actions);
        apply_u64_env("COMPUTER_USE_DEFAULT_TIMEOUT", &mut self.default_timeout_ms);
        apply_u64_env("COMPUTER_USE_IDLE_TIMEOUT_MS", &mut self.idle_timeout_ms);
        apply_u64_env("COMPUTER_USE_REF_EXPIRY_MS", &mut self.ref_expiry_ms);
        apply_path_env("COMPUTER_USE_HELPER_PATH", &mut self.helper_path);
        apply_path_env("COMPUTER_USE_DAEMON_SOCKET", &mut self.daemon_socket);
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConfigOverlay {
    screenshot_dir: Option<PathBuf>,
    annotate: Option<bool>,
    max_output: Option<usize>,
    allowed_apps: Option<Vec<String>>,
    denied_apps: Option<Vec<String>>,
    confirm_actions: Option<Vec<String>>,
    default_timeout_ms: Option<u64>,
    idle_timeout_ms: Option<u64>,
    ref_expiry_ms: Option<u64>,
    helper_path: Option<PathBuf>,
    daemon_socket: Option<PathBuf>,
}

fn config_paths(custom_path: Option<PathBuf>) -> Vec<PathBuf> {
    match custom_path {
        Some(path) => vec![path],
        None => vec![
            ComputerUseConfig::default_path(),
            ComputerUseConfig::project_path(),
        ],
    }
}

fn helper_path_candidates(path: &std::path::Path) -> Vec<PathBuf> {
    if path.extension().is_some_and(|ext| ext == "app") {
        vec![path.join("Contents/MacOS/ComputerUseHelper")]
    } else {
        vec![path.to_path_buf()]
    }
}

fn default_confirm_actions() -> Vec<String> {
    [
        "external_send",
        "purchase",
        "destructive",
        "credential",
        "system_settings",
    ]
    .into_iter()
    .map(ToOwned::to_owned)
    .collect()
}

fn home_dir() -> Option<PathBuf> {
    env::var_os("HOME").map(PathBuf::from)
}

fn split_csv(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

fn apply_path_env(name: &str, target: &mut PathBuf) {
    if let Ok(value) = env::var(name) {
        *target = PathBuf::from(value);
    }
}

fn apply_vec_env(name: &str, target: &mut Vec<String>) {
    if let Ok(value) = env::var(name) {
        *target = split_csv(&value);
    }
}

fn apply_bool_env(name: &str, target: &mut bool) {
    if let Ok(value) = env::var(name) {
        *target = parse_bool(&value).unwrap_or(*target);
    }
}

fn apply_u64_env(name: &str, target: &mut u64) {
    if let Ok(value) = env::var(name) {
        *target = value.parse().unwrap_or(*target);
    }
}

fn apply_usize_env(name: &str, target: &mut usize) {
    if let Ok(value) = env::var(name) {
        *target = value.parse().unwrap_or(*target);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_has_safety_confirmations() {
        let config = ComputerUseConfig::default();
        assert!(config.confirm_actions.contains(&"destructive".to_string()));
        assert_eq!(config.max_output, 50_000);
        assert_eq!(config.ref_expiry_ms, 30_000);
    }

    #[test]
    fn parses_bool_values() {
        assert_eq!(parse_bool("yes"), Some(true));
        assert_eq!(parse_bool("off"), Some(false));
        assert_eq!(parse_bool("maybe"), None);
    }

    #[test]
    fn splits_csv_without_empty_items() {
        assert_eq!(split_csv("a, b,,c"), vec!["a", "b", "c"]);
    }

    #[test]
    fn overlay_preserves_unspecified_defaults() {
        let mut config = ComputerUseConfig::default();
        config.apply_overlay(ConfigOverlay {
            max_output: Some(123),
            ..ConfigOverlay::default()
        });
        assert_eq!(config.max_output, 123);
        assert_eq!(config.default_timeout_ms, 25_000);
        assert!(config.confirm_actions.contains(&"purchase".to_string()));
    }

    #[test]
    fn helper_app_path_resolves_to_bundle_executable() {
        let path = PathBuf::from("/tmp/Computer Use Helper.app");
        assert_eq!(
            helper_path_candidates(&path),
            vec![PathBuf::from(
                "/tmp/Computer Use Helper.app/Contents/MacOS/ComputerUseHelper"
            )]
        );
    }
}
