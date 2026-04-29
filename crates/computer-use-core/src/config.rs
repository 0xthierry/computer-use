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
            confirm_actions: vec![
                "external_send".to_string(),
                "purchase".to_string(),
                "destructive".to_string(),
                "credential".to_string(),
                "system_settings".to_string(),
            ],
            default_timeout_ms: 25_000,
            idle_timeout_ms: 300_000,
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

    pub fn project_path() -> PathBuf {
        PathBuf::from("computer-use.json")
    }

    pub fn load(custom_path: Option<PathBuf>) -> Result<Self, ConfigError> {
        let mut config = Self::default();
        let paths = match custom_path {
            Some(path) => vec![path],
            None => vec![Self::default_path(), Self::project_path()],
        };

        for path in paths {
            if path.exists() {
                let contents = fs::read_to_string(&path).map_err(|source| ConfigError::Read {
                    path: path.clone(),
                    source,
                })?;
                let overlay: Self =
                    serde_json::from_str(&contents).map_err(|source| ConfigError::Parse {
                        path: path.clone(),
                        source,
                    })?;
                config = overlay;
            }
        }

        config.apply_env();
        Ok(config)
    }

    fn apply_env(&mut self) {
        if let Ok(value) = env::var("COMPUTER_USE_SCREENSHOT_DIR") {
            self.screenshot_dir = PathBuf::from(value);
        }
        if let Ok(value) = env::var("COMPUTER_USE_ANNOTATE") {
            self.annotate = parse_bool(&value).unwrap_or(self.annotate);
        }
        if let Ok(value) = env::var("COMPUTER_USE_MAX_OUTPUT") {
            self.max_output = value.parse().unwrap_or(self.max_output);
        }
        if let Ok(value) = env::var("COMPUTER_USE_ALLOWED_APPS") {
            self.allowed_apps = split_csv(&value);
        }
        if let Ok(value) = env::var("COMPUTER_USE_DENIED_APPS") {
            self.denied_apps = split_csv(&value);
        }
        if let Ok(value) = env::var("COMPUTER_USE_CONFIRM_ACTIONS") {
            self.confirm_actions = split_csv(&value);
        }
        if let Ok(value) = env::var("COMPUTER_USE_DEFAULT_TIMEOUT") {
            self.default_timeout_ms = value.parse().unwrap_or(self.default_timeout_ms);
        }
        if let Ok(value) = env::var("COMPUTER_USE_IDLE_TIMEOUT_MS") {
            self.idle_timeout_ms = value.parse().unwrap_or(self.idle_timeout_ms);
        }
        if let Ok(value) = env::var("COMPUTER_USE_HELPER_PATH") {
            self.helper_path = PathBuf::from(value);
        }
        if let Ok(value) = env::var("COMPUTER_USE_DAEMON_SOCKET") {
            self.daemon_socket = PathBuf::from(value);
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_has_safety_confirmations() {
        let config = ComputerUseConfig::default();
        assert!(config.confirm_actions.contains(&"destructive".to_string()));
        assert_eq!(config.max_output, 50_000);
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
}
