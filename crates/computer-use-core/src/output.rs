use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidArguments,
    NotImplemented,
    HelperUnavailable,
    PermissionDenied,
    StaleRef,
    ApprovalRequired,
    PolicyDenied,
    Io,
    Config,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
    pub code: ErrorCode,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery: Option<String>,
}

impl ErrorBody {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            recovery: None,
        }
    }

    pub fn with_recovery(mut self, recovery: impl Into<String>) -> Self {
        self.recovery = Some(recovery.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StandardResponse<T> {
    Success {
        success: bool,
        data: T,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        warnings: Vec<String>,
        duration_ms: u128,
    },
    Failure {
        success: bool,
        error: ErrorBody,
        duration_ms: u128,
    },
}

impl<T> StandardResponse<T> {
    pub fn success(data: T, duration_ms: u128) -> Self {
        Self::Success {
            success: true,
            data,
            warnings: Vec::new(),
            duration_ms,
        }
    }

    pub fn failure(error: ErrorBody, duration_ms: u128) -> Self {
        Self::Failure {
            success: false,
            error,
            duration_ms,
        }
    }
}
