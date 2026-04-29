use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidArguments,
    NotImplemented,
    AppNotFound,
    AmbiguousApp,
    Timeout,
    HelperUnavailable,
    PermissionDenied,
    StaleRef,
    ApprovalRequired,
    PolicyDenied,
    Io,
    Config,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSuggestion {
    pub name: String,
    #[serde(rename = "bundleId")]
    pub bundle_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub running: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
    pub code: ErrorCode,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestions: Option<Vec<AppSuggestion>>,
}

impl ErrorBody {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            recovery: None,
            suggestions: None,
        }
    }

    pub fn with_recovery(mut self, recovery: impl Into<String>) -> Self {
        self.recovery = Some(recovery.into());
        self
    }

    pub fn with_suggestions(mut self, suggestions: Vec<AppSuggestion>) -> Self {
        self.suggestions = Some(suggestions);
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn success_response_serializes_with_standard_shape() {
        let response = StandardResponse::success(json!({ "answer": 42 }), 7);
        let value = serde_json::to_value(response).expect("response serializes");

        assert_eq!(value["success"], true);
        assert_eq!(value["data"]["answer"], 42);
        assert_eq!(value["duration_ms"], 7);
        assert!(
            value.get("warnings").is_none(),
            "empty warnings are omitted"
        );
        assert!(value.get("error").is_none());
    }

    #[test]
    fn failure_response_serializes_with_error_code_and_recovery() {
        let response: StandardResponse<Value> = StandardResponse::failure(
            ErrorBody::new(ErrorCode::StaleRef, "ref expired").with_recovery("Run snapshot again."),
            9,
        );
        let value = serde_json::to_value(response).expect("response serializes");

        assert_eq!(value["success"], false);
        assert_eq!(value["error"]["code"], "stale_ref");
        assert_eq!(value["error"]["message"], "ref expired");
        assert_eq!(value["error"]["recovery"], "Run snapshot again.");
        assert_eq!(value["duration_ms"], 9);
        assert!(value.get("data").is_none());
    }

    #[test]
    fn failure_response_can_include_app_suggestions() {
        let response: StandardResponse<Value> = StandardResponse::failure(
            ErrorBody::new(ErrorCode::AmbiguousApp, "multiple").with_suggestions(vec![
                AppSuggestion {
                    name: "Brave Browser".to_string(),
                    bundle_id: "com.brave.Browser".to_string(),
                    path: Some("/Applications/Brave Browser.app".to_string()),
                    running: true,
                },
            ]),
            1,
        );
        let value = serde_json::to_value(response).expect("response serializes");

        assert_eq!(value["error"]["code"], "ambiguous_app");
        assert_eq!(
            value["error"]["suggestions"][0]["bundleId"],
            "com.brave.Browser"
        );
    }
}
