mod cli;

use clap::Parser;
use computer_use_core::{ComputerUseConfig, ErrorBody, ErrorCode, StandardResponse, run_doctor};
use serde::Serialize;
use serde_json::{Value, json};
use std::{process::Command as ProcessCommand, time::Instant};

use crate::cli::{Cli, Commands, ConfigCommand, PermissionKind, PermissionsCommand};

fn main() {
    let started = Instant::now();
    let cli = Cli::parse();
    let config = match ComputerUseConfig::load(cli.config.clone()) {
        Ok(config) => config,
        Err(error) => {
            print_failure(
                cli.json,
                started,
                ErrorBody::new(ErrorCode::Config, error.to_string()),
                2,
            );
            return;
        }
    };

    let result = execute(&cli, &config, started);
    if let Err(exit) = result {
        print_failure(cli.json, started, exit.error, exit.code);
    }
}

fn execute(cli: &Cli, config: &ComputerUseConfig, started: Instant) -> Result<(), CliExit> {
    match &cli.command {
        Commands::Doctor => {
            let report = run_doctor(config);
            if cli.json {
                print_json_success(&report, started)?;
            } else {
                print_doctor(&report);
            }
            Ok(())
        }
        Commands::Config { command } => match command {
            ConfigCommand::Path => print_value(
                cli.json,
                json!({ "path": ComputerUseConfig::default_path() }),
                started,
            ),
            ConfigCommand::Show => {
                let value = serde_json::to_value(config).map_err(|error| {
                    CliExit::new(
                        ErrorCode::Io,
                        format!("failed to serialize config: {error}"),
                        1,
                    )
                })?;
                print_value(cli.json, value, started)
            }
        },
        Commands::Permissions { command } => handle_permissions(cli, command, started),
        Commands::Apps
        | Commands::Open { .. }
        | Commands::Activate { .. }
        | Commands::Snapshot(_)
        | Commands::Screenshot(_)
        | Commands::Click(_)
        | Commands::Dblclick(_)
        | Commands::Rightclick(_)
        | Commands::Focus { .. }
        | Commands::Fill { .. }
        | Commands::SetValue { .. }
        | Commands::Type { .. }
        | Commands::Keyboard { .. }
        | Commands::Press { .. }
        | Commands::Keydown { .. }
        | Commands::Keyup { .. }
        | Commands::Scroll { .. }
        | Commands::ScrollIntoView { .. }
        | Commands::Drag(_)
        | Commands::Action { .. }
        | Commands::Actions { .. }
        | Commands::Get { .. }
        | Commands::Is { .. }
        | Commands::Mouse { .. }
        | Commands::Batch(_)
        | Commands::Install
        | Commands::Approvals { .. }
        | Commands::Session { .. }
        | Commands::Stream { .. }
        | Commands::Dashboard { .. }
        | Commands::Skills { .. } => helper_not_implemented(cli.json, started),
    }
}

fn handle_permissions(
    cli: &Cli,
    command: &PermissionsCommand,
    started: Instant,
) -> Result<(), CliExit> {
    match command {
        PermissionsCommand::Status | PermissionsCommand::Request { .. } => {
            helper_not_implemented(cli.json, started)
        }
        PermissionsCommand::Open { permission } => {
            let url = match permission {
                PermissionKind::Accessibility => {
                    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
                }
                PermissionKind::ScreenRecording => {
                    "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"
                }
            };
            ProcessCommand::new("open")
                .arg(url)
                .status()
                .map_err(|error| {
                    CliExit::new(
                        ErrorCode::Io,
                        format!("failed to open System Settings: {error}"),
                        1,
                    )
                })?;
            print_value(cli.json, json!({ "opened": url }), started)
        }
    }
}

fn helper_not_implemented(_json_output: bool, _started: Instant) -> Result<(), CliExit> {
    Err(CliExit {
        error: ErrorBody::new(
            ErrorCode::NotImplemented,
            "This command is part of the public CLI schema, but the daemon/helper execution path is not implemented yet.",
        )
        .with_recovery("Use `computer-use doctor` to inspect scaffold status, then implement the Swift helper and daemon phases."),
        code: 2,
    })
}

fn print_value(json_output: bool, data: Value, started: Instant) -> Result<(), CliExit> {
    if json_output {
        print_json_success(&data, started)
    } else {
        let output = serde_json::to_string_pretty(&data).map_err(|error| {
            CliExit::new(
                ErrorCode::Io,
                format!("failed to serialize output: {error}"),
                1,
            )
        })?;
        println!("{output}");
        Ok(())
    }
}

fn print_json_success<T: Serialize>(data: &T, started: Instant) -> Result<(), CliExit> {
    let value = serde_json::to_value(data).map_err(|error| {
        CliExit::new(
            ErrorCode::Io,
            format!("failed to serialize response data: {error}"),
            1,
        )
    })?;
    let response = StandardResponse::success(value, started.elapsed().as_millis());
    let output = serde_json::to_string_pretty(&response).map_err(|error| {
        CliExit::new(
            ErrorCode::Io,
            format!("failed to serialize response: {error}"),
            1,
        )
    })?;
    println!("{output}");
    Ok(())
}

fn print_doctor(report: &computer_use_core::DoctorReport) {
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

fn print_failure(json_output: bool, started: Instant, error: ErrorBody, code: i32) {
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

#[derive(Debug)]
struct CliExit {
    error: ErrorBody,
    code: i32,
}

impl CliExit {
    fn new(code: ErrorCode, message: impl Into<String>, exit_code: i32) -> Self {
        Self {
            error: ErrorBody::new(code, message),
            code: exit_code,
        }
    }
}

#[allow(dead_code)]
fn _keep_args_used_for_schema(command: &Commands) -> usize {
    // Keep the schema structs intentionally exercised so future refactors do not delete fields
    // before the helper implementation consumes them.
    format!("{command:?}").len()
}
