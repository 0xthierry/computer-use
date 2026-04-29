use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "computer-use")]
#[command(version, about = "macOS computer-use CLI", long_about = None)]
pub(crate) struct Cli {
    /// Session name used for snapshots, refs, and approvals.
    #[arg(
        long,
        global = true,
        env = "COMPUTER_USE_SESSION",
        default_value = "default"
    )]
    pub(crate) session: String,

    /// Read configuration from this JSON file instead of the default locations.
    #[arg(long, global = true)]
    pub(crate) config: Option<PathBuf>,

    /// Emit machine-readable JSON.
    #[arg(long, global = true)]
    pub(crate) json: bool,

    #[command(subcommand)]
    pub(crate) command: Commands,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Commands {
    /// List running/recent/installed applications.
    Apps,
    /// Launch or activate an app and start a session.
    Open(AppTargetArgs),
    /// Bring an app to the foreground.
    Activate(AppTargetArgs),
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
    Type(TypeArgs),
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
    Scroll(ScrollArgs),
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
    /// Wait for time or a generic app condition.
    Wait(WaitArgs),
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
    /// Optional future live screenshot/control streaming; currently returns not_implemented.
    Stream {
        #[command(subcommand)]
        command: StreamCommand,
    },
    /// Optional future local dashboard; currently returns not_implemented.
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
    /// Internal daemon entrypoint. Not part of the public CLI.
    #[command(name = "__daemon", hide = true)]
    Daemon(DaemonArgs),
}

#[derive(Debug, Args)]
pub(crate) struct AppTargetArgs {
    /// App name or unambiguous partial name.
    pub(crate) app: Option<String>,
    /// Match an app by bundle identifier.
    #[arg(long)]
    pub(crate) bundle_id: Option<String>,
    /// Match an app by .app bundle path.
    #[arg(long)]
    pub(crate) path: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub(crate) struct SnapshotArgs {
    #[arg(short = 'i', long)]
    pub(crate) interactive: bool,
    #[arg(short = 'c', long)]
    pub(crate) compact: bool,
    #[arg(short = 'd', long)]
    pub(crate) depth: Option<usize>,
    #[arg(long)]
    pub(crate) focused: bool,
    #[arg(long)]
    pub(crate) app: Option<String>,
    #[arg(long)]
    pub(crate) window: Option<String>,
    #[arg(long)]
    pub(crate) urls: bool,
    #[arg(long)]
    pub(crate) content_boundaries: bool,
}

#[derive(Debug, Args)]
pub(crate) struct ScreenshotArgs {
    pub(crate) path: Option<PathBuf>,
    /// Draw labels and boxes for refs from the latest fresh snapshot.
    #[arg(long)]
    pub(crate) annotate: bool,
}

#[derive(Debug, Args)]
pub(crate) struct ClickArgs {
    pub(crate) target: String,
    pub(crate) y: Option<f64>,
    #[arg(long, value_enum, default_value_t = CliMouseButton::Left)]
    pub(crate) button: CliMouseButton,
    #[arg(long, default_value_t = 1)]
    pub(crate) count: u8,
}

#[derive(Debug, Args)]
pub(crate) struct ClickTargetArgs {
    pub(crate) target: String,
    pub(crate) y: Option<f64>,
}

#[derive(Debug, Args)]
pub(crate) struct TypeArgs {
    pub(crate) text_or_target: String,
    pub(crate) text: Option<String>,
}

#[derive(Debug, Args)]
pub(crate) struct ScrollArgs {
    pub(crate) target_or_direction: String,
    pub(crate) direction_or_amount: Option<String>,
    pub(crate) amount: Option<f64>,
}

#[derive(Debug, Args)]
pub(crate) struct DragArgs {
    pub(crate) start: String,
    pub(crate) second: String,
    pub(crate) third: Option<String>,
    pub(crate) fourth: Option<String>,
    #[arg(long)]
    pub(crate) duration_ms: Option<u64>,
    #[arg(long)]
    pub(crate) steps: Option<u16>,
}

#[derive(Debug, Args)]
pub(crate) struct WaitArgs {
    /// Sleep for this many seconds.
    #[arg(long)]
    pub(crate) seconds: Option<f64>,
    /// App name, bundle id, or unambiguous partial name.
    #[arg(long)]
    pub(crate) app: Option<String>,
    /// Match the waited app by bundle identifier.
    #[arg(long)]
    pub(crate) bundle_id: Option<String>,
    /// Wait until the app is frontmost.
    #[arg(long)]
    pub(crate) frontmost: bool,
    /// Wait until the app is running.
    #[arg(long)]
    pub(crate) running: bool,
    /// Maximum wait for app conditions.
    #[arg(long, default_value_t = 5000)]
    pub(crate) timeout_ms: u64,
}

#[derive(Debug, Args)]
pub(crate) struct BatchArgs {
    pub(crate) commands: Vec<String>,
    #[arg(long)]
    pub(crate) json_stdin: bool,
    /// Continue running later commands after a command fails.
    #[arg(long)]
    pub(crate) continue_on_error: bool,
    /// Deprecated: batch now stops on first failure by default.
    #[arg(long, hide = true)]
    pub(crate) bail: bool,
}

#[derive(Debug, Args)]
pub(crate) struct DaemonArgs {
    #[arg(long)]
    pub(crate) socket: PathBuf,
}

#[derive(Debug, Subcommand)]
pub(crate) enum KeyboardCommand {
    Type { text: String },
}

#[derive(Debug, Subcommand)]
pub(crate) enum GetCommand {
    Text { target: String },
    Value { target: String },
    Attr { target: String, attr: String },
    Box { target: String },
}

#[derive(Debug, Subcommand)]
pub(crate) enum IsCommand {
    Enabled { target: String },
    Focused { target: String },
    Visible { target: String },
}

#[derive(Debug, Subcommand)]
pub(crate) enum MouseCommand {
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
pub(crate) enum PermissionsCommand {
    Status,
    Request { permission: PermissionKind },
    Open { permission: PermissionKind },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum PermissionKind {
    Accessibility,
    ScreenRecording,
}

#[derive(Debug, Subcommand)]
pub(crate) enum ApprovalsCommand {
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
pub(crate) enum SessionCommand {
    List,
    Current,
    Close {
        name: Option<String>,
        #[arg(long)]
        all: bool,
    },
}

#[derive(Debug, Subcommand)]
pub(crate) enum ConfigCommand {
    Path,
    Show,
}

#[derive(Debug, Subcommand)]
pub(crate) enum StreamCommand {
    Enable {
        #[arg(long)]
        port: Option<u16>,
    },
    Status,
    Disable,
}

#[derive(Debug, Subcommand)]
pub(crate) enum DashboardCommand {
    Start,
    Status,
    Stop,
}

#[derive(Debug, Subcommand)]
pub(crate) enum SkillsCommand {
    List,
    Get { name: String },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum CliMouseButton {
    Left,
    Right,
    Middle,
}
