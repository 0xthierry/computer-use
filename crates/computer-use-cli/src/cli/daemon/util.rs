use computer_use_core::{ErrorBody, ErrorCode};

use crate::cli::output::CliExit;

pub(super) fn contains_app(apps: &[String], bundle_id: &str) -> bool {
    apps.iter().any(|item| item == bundle_id)
}

pub(super) fn parse_f64(value: &str, name: &str) -> Result<f64, ErrorBody> {
    value
        .parse::<f64>()
        .map_err(|_| invalid_args(format!("{name} must be a number")))
}

pub(super) fn stale_ref() -> ErrorBody {
    ErrorBody::new(
        ErrorCode::StaleRef,
        "ref is missing or expired; run `computer-use snapshot` again",
    )
}

pub(super) fn helper_missing() -> ErrorBody {
    ErrorBody::new(
        ErrorCode::HelperUnavailable,
        "Swift helper executable was not found",
    )
    .with_recovery("Run scripts/build-helper-swiftc.sh or `computer-use install`.")
}

pub(super) fn helper_error(message: impl Into<String>) -> ErrorBody {
    ErrorBody::new(ErrorCode::HelperUnavailable, message)
}

pub(super) fn invalid_args(message: impl Into<String>) -> ErrorBody {
    ErrorBody::new(ErrorCode::InvalidArguments, message)
}

pub(super) fn parse_error(error: impl std::fmt::Display) -> ErrorBody {
    ErrorBody::new(
        ErrorCode::Io,
        format!("failed to parse protocol data: {error}"),
    )
}

pub(super) fn io_exit(error: std::io::Error) -> CliExit {
    CliExit::new(ErrorCode::Io, error.to_string(), 1)
}

pub(super) fn exit_for(error: &ErrorBody) -> i32 {
    match error.code {
        ErrorCode::Io | ErrorCode::Config | ErrorCode::HelperUnavailable => 1,
        _ => 2,
    }
}
