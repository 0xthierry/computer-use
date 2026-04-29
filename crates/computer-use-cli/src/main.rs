use clap::{Args, Parser, Subcommand, ValueEnum};
use computer_use_core::{ComputerUseConfig, ErrorBody, ErrorCode, StandardResponse, run_doctor};
use serde::Serialize;
use serde_json::{Value, json};
use std::{path::PathBuf, process::Command as ProcessCommand, time::Instant};

#[derive(Debug, Parser)]
#[command(name = "computer-use")]
#[command(version, about = "macOS computer-use CLI", long_about = None)]
struct Cli {
    /// Session name used for snapshots, refs, and approvals.
    #[arg(
        long,
        global = true,
        env = "COMPUTER_USE_SESSION",
        default_value = "default"
    )]
    session: String,

    /// Read configuration from this JSON file instead of the default locations.
    #[arg(long, global = true)]
    config: Option<PathBuf>,

    /// Emit machine-readable JSON.
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// List running/recent/installed applications.
    Apps,
    /// Launch or activate an app and start a session.
    Open { app: String },
    /// Bring an app to the foreground.
    Activate { app: String },
    /// Capture app/window state, accessibility tree, refs, and screenshot metadata.
    Snapshot(SnapshotArgs),
    /// Capture a screenshot of the current target.
    Screenshot(ScreenshotArgs),
    /// Click a ref (`@e1`) or screenshot coordinate pair.
    Click(ClickArgs),
    /// Double-click a ref or screenshot coordinate pair.
    Dblclick(ClickTargetArgs),
    /// Right-click a ref or screenshot coordinate pair.
    Rightclick(ClickTargetArgs),
    /// Focus an accessibility element.
    Focus { target: String },
    /// Set a field semantically, falling back to keyboard input in the helper.
    Fill { target: String, text: String },
    /// Strictly set AXValue for an accessibility element.
    #[command(name = "set-value")]
    SetValue { target: String, value: String },
    /// Type text into current focus or into a target ref.
    Type { args: Vec<String> },
    /// Keyboard-oriented commands.
    Keyboard {
        #[command(subcommand)]
        command: KeyboardCommand,
    },
    /// Press a key or key-combination, e.g. Enter or Command+L.
    Press { key: String },
    /// Press and hold a key.
    Keydown { key: String },
    /// Release a held key.
    Keyup { key: String },
    /// Scroll current focus or a target ref.
    Scroll { args: Vec<String> },
    /// Scroll an element into view.
    #[command(name = "scrollintoview", alias = "scroll-into-view")]
    ScrollIntoView { target: String },
    /// Drag between coordinates or refs.
    Drag(DragArgs),
    /// Invoke a secondary accessibility action.
    Action { target: String, action: String },
    /// List accessibility actions for a ref.
    Actions { target: String },
    /// Read an attribute from a ref.
    Get {
        #[command(subcommand)]
        command: GetCommand,
    },
    /// Check boolean state for a ref.
    Is {
        #[command(subcommand)]
        command: IsCommand,
    },
    /// Raw mouse operations.
    Mouse {
        #[command(subcommand)]
        command: MouseCommand,
    },
    /// Run multiple commands in order.
    Batch(BatchArgs),
    /// Install or update the macOS helper app.
    Install,
    /// Run configuration, helper, permission, and environment checks.
    Doctor,
    /// Inspect or open macOS permission panes.
    Permissions {
        #[command(subcommand)]
        command: PermissionsCommand,
    },
    /// Manage per-app approvals.
    Approvals {
        #[command(subcommand)]
        command: ApprovalsCommand,
    },
    /// Manage sessions.
    Session {
        #[command(subcommand)]
        command: SessionCommand,
    },
    /// Manage optional live screenshot/control streaming.
    Stream {
        #[command(subcommand)]
        command: StreamCommand,
    },
    /// Manage the optional local dashboard.
    Dashboard {
        #[command(subcommand)]
        command: DashboardCommand,
    },
    /// Inspect configuration.
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },
    /// List or print bundled app-use instructions.
    Skills {
        #[command(subcommand)]
        command: SkillsCommand,
    },
}

#[derive(Debug, Args)]
struct SnapshotArgs {
    /// Interactive/actionable elements only.
    #[arg(short = 'i', long)]
    interactive: bool,
    /// Compact tree output.
    #[arg(short = 'c', long)]
    compact: bool,
    /// Maximum accessibility-tree depth.
    #[arg(short = 'd', long)]
    depth: Option<usize>,
    /// Limit output to the focused branch.
    #[arg(long)]
    focused: bool,
    /// Snapshot a specific app name or bundle identifier.
    #[arg(long)]
    app: Option<String>,
    /// Snapshot a specific window title.
    #[arg(long)]
    window: Option<String>,
    /// Include detected URLs where available.
    #[arg(long)]
    urls: bool,
    /// Wrap app-visible text in content-boundary markers.
    #[arg(long)]
    content_boundaries: bool,
}

#[derive(Debug, Args)]
struct ScreenshotArgs {
    path: Option<PathBuf>,
    #[arg(long)]
    annotate: bool,
}

#[derive(Debug, Args)]
struct ClickArgs {
    target: String,
    y: Option<f64>,
    #[arg(long, value_enum, default_value_t = CliMouseButton::Left)]
    button: CliMouseButton,
    #[arg(long, default_value_t = 1)]
    count: u8,
}

#[derive(Debug, Args)]
struct ClickTargetArgs {
    target: String,
    y: Option<f64>,
}

#[derive(Debug, Args)]
struct DragArgs {
    start: String,
    args: Vec<String>,
    #[arg(long)]
    duration_ms: Option<u64>,
    #[arg(long)]
    steps: Option<u16>,
}

#[derive(Debug, Args)]
struct BatchArgs {
    commands: Vec<String>,
    #[arg(long)]
    json_stdin: bool,
}

#[derive(Debug, Subcommand)]
enum KeyboardCommand {
    Type { text: String },
}

#[derive(Debug, Subcommand)]
enum GetCommand {
    Text { target: String },
    Value { target: String },
    Attr { target: String, attr: String },
    Box { target: String },
}

#[derive(Debug, Subcommand)]
enum IsCommand {
    Enabled { target: String },
    Focused { target: String },
    Visible { target: String },
}

#[derive(Debug, Subcommand)]
enum MouseCommand {
    Move {
        x: f64,
        y: f64,
    },
    Down {
        #[arg(value_enum, default_value_t = CliMouseButton::Left)]
        button: CliMouseButton,
    },
    Up {
        #[arg(value_enum, default_value_t = CliMouseButton::Left)]
        button: CliMouseButton,
    },
    Click {
        x: f64,
        y: f64,
    },
    Wheel {
        dy: f64,
        dx: Option<f64>,
    },
}

#[derive(Debug, Subcommand)]
enum PermissionsCommand {
    Status,
    Request { permission: PermissionKind },
    Open { permission: PermissionKind },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum PermissionKind {
    Accessibility,
    ScreenRecording,
}

#[derive(Debug, Subcommand)]
enum ApprovalsCommand {
    List,
    Add {
        bundle_id: String,
        #[arg(long = "session-approval")]
        approval_session: bool,
        #[arg(long)]
        persist: bool,
    },
    Remove {
        bundle_id: String,
    },
    Clear,
}

#[derive(Debug, Subcommand)]
enum SessionCommand {
    List,
    Current,
    Close { name: Option<String> },
}

#[derive(Debug, Subcommand)]
enum ConfigCommand {
    Path,
    Show,
}

#[derive(Debug, Subcommand)]
enum StreamCommand {
    Enable {
        #[arg(long)]
        port: Option<u16>,
    },
    Status,
    Disable,
}

#[derive(Debug, Subcommand)]
enum DashboardCommand {
    Start,
    Status,
    Stop,
}

#[derive(Debug, Subcommand)]
enum SkillsCommand {
    List,
    Get { name: String },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliMouseButton {
    Left,
    Right,
    Middle,
}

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
            ConfigCommand::Show => print_value(
                cli.json,
                serde_json::to_value(config).expect("config serializes"),
                started,
            ),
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
        println!(
            "{}",
            serde_json::to_string_pretty(&data).expect("value serializes")
        );
        Ok(())
    }
}

fn print_json_success<T: Serialize>(data: &T, started: Instant) -> Result<(), CliExit> {
    let value = serde_json::to_value(data).expect("response data serializes");
    let response = StandardResponse::success(value, started.elapsed().as_millis());
    println!(
        "{}",
        serde_json::to_string_pretty(&response).expect("response serializes")
    );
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
        eprintln!(
            "{}",
            serde_json::to_string_pretty(&response).expect("response serializes")
        );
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
