use computer_use_core::{
    AppTargetSpec, DaemonRequest, ErrorBody, ErrorCode, GetAttr, KeyPhase, MouseAction,
    MouseButton, ScreenshotRequest, SnapshotRequest,
};

use super::args;
use super::output::CliExit;
use super::schema::{
    AppTargetArgs, Commands, GetCommand, IsCommand, KeyboardCommand, MouseCommand,
};

pub(crate) fn daemon_request(command: &Commands) -> Result<DaemonRequest, CliExit> {
    match command {
        Commands::Apps => Ok(DaemonRequest::Apps),
        Commands::Open(args) => Ok(DaemonRequest::Open {
            target: app_target(args)?,
        }),
        Commands::Activate(args) => Ok(DaemonRequest::Activate {
            target: app_target(args)?,
        }),
        Commands::Snapshot(args) => Ok(DaemonRequest::Snapshot(SnapshotRequest {
            interactive: args.interactive,
            compact: args.compact,
            depth: args.depth,
            focused: args.focused,
            app: args.app.clone(),
            window: args.window.clone(),
            urls: args.urls,
            content_boundaries: args.content_boundaries,
        })),
        Commands::Screenshot(args) => Ok(DaemonRequest::Screenshot(ScreenshotRequest {
            path: args.path.as_ref().map(screenshot_path_arg).transpose()?,
            annotate: args.annotate,
        })),
        Commands::Click(args) => args::click_request(args)
            .map(DaemonRequest::Click)
            .map_err(arg_exit),
        Commands::Dblclick(args) => args::click_target_request(args, MouseButton::Left, 2)
            .map(DaemonRequest::Click)
            .map_err(arg_exit),
        Commands::Rightclick(args) => args::click_target_request(args, MouseButton::Right, 1)
            .map(DaemonRequest::Click)
            .map_err(arg_exit),
        Commands::Focus { target } => Ok(DaemonRequest::Focus {
            target: target.clone(),
        }),
        Commands::Fill { target, text }
        | Commands::SetValue {
            target,
            value: text,
        } => Ok(DaemonRequest::SetValue {
            target: target.clone(),
            value: text.clone(),
        }),
        Commands::Type(args) => {
            let (target, text) = args::type_parts(args);
            Ok(DaemonRequest::TypeText { target, text })
        }
        Commands::Keyboard { command } => keyboard_request(command),
        Commands::Press { key } => key_request(key, KeyPhase::Press),
        Commands::Keydown { key } => key_request(key, KeyPhase::Down),
        Commands::Keyup { key } => key_request(key, KeyPhase::Up),
        Commands::Scroll(args) => args::scroll_request(args)
            .map(DaemonRequest::Scroll)
            .map_err(arg_exit),
        Commands::ScrollIntoView { target } => Ok(DaemonRequest::ScrollIntoView {
            target: target.clone(),
        }),
        Commands::Drag(args) => args::drag_request(args)
            .map(DaemonRequest::Drag)
            .map_err(arg_exit),
        Commands::Action { target, action } => Ok(DaemonRequest::Action {
            target: target.clone(),
            action: action.clone(),
        }),
        Commands::Actions { target } => Ok(DaemonRequest::Actions {
            target: target.clone(),
        }),
        Commands::Get { command } => get_request(command),
        Commands::Is { command } => is_request(command),
        Commands::Mouse { command } => Ok(DaemonRequest::Mouse {
            action: mouse_action(command),
        }),
        _ => Err(CliExit::new(
            ErrorCode::InvalidArguments,
            "command cannot be sent to daemon",
            2,
        )),
    }
}

fn app_target(args: &AppTargetArgs) -> Result<AppTargetSpec, CliExit> {
    let provided = usize::from(args.app.is_some())
        + usize::from(args.bundle_id.is_some())
        + usize::from(args.path.is_some());
    if provided == 0 {
        return Err(arg_exit(ErrorBody::new(
            ErrorCode::InvalidArguments,
            "app target is required; provide one of app, --bundle-id, or --path",
        )));
    }
    if provided > 1 {
        return Err(arg_exit(ErrorBody::new(
            ErrorCode::InvalidArguments,
            "provide only one of app, --bundle-id, or --path",
        )));
    }
    if let Some(app) = &args.app {
        return Ok(AppTargetSpec::name(app.clone()));
    }
    if let Some(bundle_id) = &args.bundle_id {
        return Ok(AppTargetSpec::bundle_id(bundle_id.clone()));
    }
    if let Some(path) = &args.path {
        return screenshot_path_arg(path).map(AppTargetSpec::path);
    }
    Err(arg_exit(ErrorBody::new(
        ErrorCode::InvalidArguments,
        "app target is required; provide one of app, --bundle-id, or --path",
    )))
}

fn keyboard_request(command: &KeyboardCommand) -> Result<DaemonRequest, CliExit> {
    match command {
        KeyboardCommand::Type { text } => Ok(DaemonRequest::TypeText {
            target: None,
            text: text.clone(),
        }),
    }
}

fn key_request(key: &str, phase: KeyPhase) -> Result<DaemonRequest, CliExit> {
    Ok(DaemonRequest::PressKey {
        key: key.to_string(),
        phase,
    })
}

fn get_request(command: &GetCommand) -> Result<DaemonRequest, CliExit> {
    match command {
        GetCommand::Text { target } => get(target, GetAttr::Text),
        GetCommand::Value { target } => get(target, GetAttr::Value),
        GetCommand::Attr { target, attr } => get(target, GetAttr::Named(attr.clone())),
        GetCommand::Box { target } => get(target, GetAttr::Box),
    }
}

fn get(target: &str, attr: GetAttr) -> Result<DaemonRequest, CliExit> {
    Ok(DaemonRequest::Get {
        target: target.to_string(),
        attr,
    })
}

fn is_request(command: &IsCommand) -> Result<DaemonRequest, CliExit> {
    let (target, state) = match command {
        IsCommand::Enabled { target } => (target, computer_use_core::IsState::Enabled),
        IsCommand::Focused { target } => (target, computer_use_core::IsState::Focused),
        IsCommand::Visible { target } => (target, computer_use_core::IsState::Visible),
    };
    Ok(DaemonRequest::Is {
        target: target.clone(),
        state,
    })
}

fn mouse_action(command: &MouseCommand) -> MouseAction {
    match command {
        MouseCommand::Move { x, y } => MouseAction::Move { x: *x, y: *y },
        MouseCommand::Down { button } => MouseAction::Down {
            button: args::mouse_button(*button),
        },
        MouseCommand::Up { button } => MouseAction::Up {
            button: args::mouse_button(*button),
        },
        MouseCommand::Click { x, y } => MouseAction::Click {
            x: *x,
            y: *y,
            button: MouseButton::Left,
            count: 1,
        },
        MouseCommand::Wheel { dy, dx } => MouseAction::Wheel {
            dy: *dy,
            dx: dx.unwrap_or(0.0),
        },
    }
}

fn screenshot_path_arg(path: &std::path::PathBuf) -> Result<String, CliExit> {
    let absolute = if path.is_absolute() {
        path.clone()
    } else {
        std::env::current_dir()
            .map_err(|error| CliExit::new(ErrorCode::Io, error.to_string(), 1))?
            .join(path)
    };
    Ok(absolute.to_string_lossy().into_owned())
}

fn arg_exit(error: computer_use_core::ErrorBody) -> CliExit {
    CliExit::from_error(error, 2)
}
