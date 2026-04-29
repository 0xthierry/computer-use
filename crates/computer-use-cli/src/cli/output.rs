use computer_use_core::{DoctorReport, ErrorBody, ErrorCode, StandardResponse};
use serde::Serialize;
use serde_json::Value;
use std::time::Instant;

#[derive(Debug)]
pub(crate) struct CliExit {
    pub(crate) error: ErrorBody,
    pub(crate) code: i32,
}

impl CliExit {
    pub(crate) fn new(code: ErrorCode, message: impl Into<String>, exit_code: i32) -> Self {
        Self {
            error: ErrorBody::new(code, message),
            code: exit_code,
        }
    }

    pub(crate) fn from_error(error: ErrorBody, exit_code: i32) -> Self {
        Self {
            error,
            code: exit_code,
        }
    }
}

pub(crate) fn print_value(json_output: bool, data: Value, started: Instant) -> Result<(), CliExit> {
    if json_output {
        print_json_success(&data, started)
    } else {
        let output = serde_json::to_string_pretty(&data).map_err(serialize_exit)?;
        println!("{output}");
        Ok(())
    }
}

pub(crate) fn print_json_success<T: Serialize>(data: &T, started: Instant) -> Result<(), CliExit> {
    let value = serde_json::to_value(data).map_err(serialize_exit)?;
    let response = StandardResponse::success(value, started.elapsed().as_millis());
    let output = serde_json::to_string_pretty(&response).map_err(serialize_exit)?;
    println!("{output}");
    Ok(())
}

pub(crate) fn print_doctor(report: &DoctorReport) {
    println!("Computer Use Doctor");
    println!("===================");
    for check in &report.checks {
        println!("{:30} {:?}: {}", check.name, check.status, check.message);
        if let Some(recovery) = &check.recovery {
            println!("{:30} recovery: {}", "", recovery);
        }
    }
    println!("Overall: {:?}", report.worst_status());
}

pub(crate) fn print_failure(json_output: bool, started: Instant, error: ErrorBody, code: i32) {
    if code == 0 {
        return;
    }
    if json_output {
        let response: StandardResponse<Value> =
            StandardResponse::failure(error, started.elapsed().as_millis());
        match serde_json::to_string_pretty(&response) {
            Ok(output) => eprintln!("{output}"),
            Err(error) => eprintln!("error: failed to serialize error response: {error}"),
        }
    } else {
        eprintln!("error: {}", error.message);
        if let Some(recovery) = error.recovery {
            eprintln!("recovery: {recovery}");
        }
    }
    std::process::exit(code);
}

fn serialize_exit(error: serde_json::Error) -> CliExit {
    CliExit::new(
        ErrorCode::Io,
        format!("failed to serialize response: {error}"),
        1,
    )
}
