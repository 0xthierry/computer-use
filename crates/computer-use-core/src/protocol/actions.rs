use serde::{Deserialize, Serialize};

use crate::policy::MouseButton;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyPhase {
    Press,
    Down,
    Up,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GetAttr {
    Text,
    Value,
    Box,
    Named(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IsState {
    Enabled,
    Focused,
    Visible,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MouseAction {
    Move {
        x: f64,
        y: f64,
    },
    Down {
        button: MouseButton,
    },
    Up {
        button: MouseButton,
    },
    Click {
        x: f64,
        y: f64,
        button: MouseButton,
        count: u8,
    },
    Wheel {
        dy: f64,
        dx: f64,
    },
}
