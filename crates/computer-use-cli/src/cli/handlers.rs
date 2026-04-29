use computer_use_core::{
    ApprovalScope, ComputerUseConfig, DaemonRequest, ErrorBody, ErrorCode, run_doctor,
};
use serde_json::json;
use std::process::Command as ProcessCommand;
use std::time::Instant;

use super::args;
use super::batch;
use super::daemon;
use super::dispatch;
use super::install;
use super::output::{CliExit, print_doctor, print_json_success, print_value};
use super::schema::{
    ApprovalsCommand, Cli, Commands, ConfigCommand, PermissionKind, PermissionsCommand,
    SessionCommand, SkillsCommand,
};
use super::skills;
use super::wait;

pub(crate) fn run(cli: Cli, started: Instant) -> Result<(), CliExit> {
    let config = load_config(&cli)?;
    if let Commands::Daemon(args) = cli.command {
        return daemon::run_server(config, args.socket);
    }
    execute(&cli, &config, started)
}

fn execute(cli: &Cli, config: &ComputerUseConfig, started: Instant) -> Result<(), CliExit> {
    match &cli.command {
        Commands::Doctor => handle_doctor(cli, config, started),
        Commands::Config { command } => handle_config(cli, config, command, started),
        Commands::Permissions { command } => handle_permissions(cli, config, command, started),
        Commands::Approvals { command } => handle_approvals(cli, config, command, started),
        Commands::Session { command } => handle_session(cli, config, command, started),
        Commands::Skills { command } => handle_skills(cli, command, started),
        Commands::Install => install::handle_install(cli, config, started),
        Commands::Wait(args) => wait::handle_wait(cli, config, args, started),
        Commands::Batch(args) => batch::handle_batch(cli, args, started),
        Commands::Stream { .. } => optional_not_implemented("stream"),
        Commands::Dashboard { .. } => optional_not_implemented("dashboard"),
        command => handle_daemon_command(cli, config, command, started),
    }
}

fn load_config(cli: &Cli) -> Result<ComputerUseConfig, CliExit> {
    ComputerUseConfig::load(cli.config.clone()).map_err(|error| {
        CliExit::from_error(ErrorBody::new(ErrorCode::Config, error.to_string()), 2)
    })
}

fn handle_daemon_command(
    cli: &Cli,
    config: &ComputerUseConfig,
    command: &Commands,
    started: Instant,
) -> Result<(), CliExit> {
    let request = dispatch::daemon_request(command)?;
    call_and_print(cli, config, request, started)
}

fn handle_doctor(cli: &Cli, config: &ComputerUseConfig, started: Instant) -> Result<(), CliExit> {
    let report = run_doctor(config);
    if cli.json {
        print_json_success(&report, started)
    } else {
        print_doctor(&report);
        Ok(())
    }
}

fn handle_config(
    cli: &Cli,
    config: &ComputerUseConfig,
    command: &ConfigCommand,
    started: Instant,
) -> Result<(), CliExit> {
    match command {
        ConfigCommand::Path => print_value(
            cli.json,
            json!({ "path": ComputerUseConfig::default_path() }),
            started,
        ),
        ConfigCommand::Show => print_value(
            cli.json,
            serde_json::to_value(config).map_err(json_exit)?,
            started,
        ),
    }
}

fn handle_permissions(
    cli: &Cli,
    config: &ComputerUseConfig,
    command: &PermissionsCommand,
    started: Instant,
) -> Result<(), CliExit> {
    match command {
        PermissionsCommand::Status => {
            call_and_print(cli, config, DaemonRequest::PermissionsStatus, started)
        }
        PermissionsCommand::Request { permission } => call_and_print(
            cli,
            config,
            DaemonRequest::PermissionsRequest {
                permission: permission_name(*permission).to_string(),
            },
            started,
        ),
        PermissionsCommand::Open { permission } => open_permission_pane(cli, *permission, started),
    }
}

fn handle_approvals(
    cli: &Cli,
    config: &ComputerUseConfig,
    command: &ApprovalsCommand,
    started: Instant,
) -> Result<(), CliExit> {
    let request = match command {
        ApprovalsCommand::List => DaemonRequest::ApprovalsList,
        ApprovalsCommand::Add {
            bundle_id,
            approval_session,
            persist,
        } => DaemonRequest::ApprovalsAdd {
            bundle_id: bundle_id.clone(),
            scope: approval_scope(*approval_session, *persist)?,
        },
        ApprovalsCommand::Remove { bundle_id } => DaemonRequest::ApprovalsRemove {
            bundle_id: bundle_id.clone(),
        },
        ApprovalsCommand::Clear => DaemonRequest::ApprovalsClear,
    };
    call_and_print(cli, config, request, started)
}

fn handle_session(
    cli: &Cli,
    config: &ComputerUseConfig,
    command: &SessionCommand,
    started: Instant,
) -> Result<(), CliExit> {
    let request = match command {
        SessionCommand::List => DaemonRequest::SessionList,
        SessionCommand::Current => DaemonRequest::SessionCurrent,
        SessionCommand::Close { name, all } => DaemonRequest::SessionClose {
            name: name.clone(),
            all: *all,
        },
    };
    call_and_print(cli, config, request, started)
}

fn handle_skills(cli: &Cli, command: &SkillsCommand, started: Instant) -> Result<(), CliExit> {
    let data = match command {
        SkillsCommand::List => skills::list(),
        SkillsCommand::Get { name } => skills::get(name).map_err(arg_exit)?,
    };
    print_value(cli.json, data, started)
}

fn call_and_print(
    cli: &Cli,
    config: &ComputerUseConfig,
    request: DaemonRequest,
    started: Instant,
) -> Result<(), CliExit> {
    let data = daemon::request(config, cli.config.as_deref(), &cli.session, request)?;
    print_value(cli.json, data, started)
}

fn open_permission_pane(
    cli: &Cli,
    permission: PermissionKind,
    started: Instant,
) -> Result<(), CliExit> {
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
        .map_err(io_exit)?;
    print_value(cli.json, json!({ "opened": url }), started)
}

fn approval_scope(session_flag: bool, persist: bool) -> Result<ApprovalScope, CliExit> {
    match args::approval_scope(session_flag, persist).map_err(arg_exit)? {
        "persist" => Ok(ApprovalScope::Persist),
        _ => Ok(ApprovalScope::Session),
    }
}

fn optional_not_implemented(feature: &str) -> Result<(), CliExit> {
    Err(CliExit::from_error(
        ErrorBody::new(
            ErrorCode::NotImplemented,
            format!("{feature} is an optional later feature and is not implemented yet"),
        ),
        2,
    ))
}

fn permission_name(permission: PermissionKind) -> &'static str {
    match permission {
        PermissionKind::Accessibility => "accessibility",
        PermissionKind::ScreenRecording => "screen_recording",
    }
}

fn arg_exit(error: ErrorBody) -> CliExit {
    CliExit::from_error(error, 2)
}

fn json_exit(error: serde_json::Error) -> CliExit {
    CliExit::new(
        ErrorCode::Io,
        format!("failed to serialize output: {error}"),
        1,
    )
}

fn io_exit(error: std::io::Error) -> CliExit {
    CliExit::new(ErrorCode::Io, error.to_string(), 1)
}
