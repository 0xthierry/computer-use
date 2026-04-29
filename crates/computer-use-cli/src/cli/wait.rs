use computer_use_core::{
    AppInfo, AppSuggestion, AppTargetSpec, ComputerUseConfig, DaemonRequest, ErrorBody, ErrorCode,
};
use serde_json::{Value, json};
use std::thread;
use std::time::{Duration, Instant};

use super::daemon;
use super::output::{CliExit, print_value};
use super::schema::{Cli, WaitArgs};

const POLL_INTERVAL: Duration = Duration::from_millis(100);

pub(crate) fn handle_wait(
    cli: &Cli,
    config: &ComputerUseConfig,
    args: &WaitArgs,
    started: Instant,
) -> Result<(), CliExit> {
    validate_wait_args(args).map_err(|error| CliExit::from_error(error, 2))?;
    let data = if let Some(seconds) = args.seconds {
        wait_seconds(seconds)?
    } else {
        wait_for_app(cli, config, args)?
    };
    print_value(cli.json, data, started)
}

fn validate_wait_args(args: &WaitArgs) -> Result<(), ErrorBody> {
    let app_target_count = usize::from(args.app.is_some()) + usize::from(args.bundle_id.is_some());
    if args.seconds.is_some() {
        if app_target_count != 0 || args.frontmost || args.running {
            return Err(invalid_wait(
                "--seconds cannot be combined with app conditions",
            ));
        }
        return Ok(());
    }
    if app_target_count != 1 {
        return Err(invalid_wait("provide exactly one of --app or --bundle-id"));
    }
    if !args.frontmost && !args.running {
        return Err(invalid_wait("provide --frontmost or --running"));
    }
    Ok(())
}

fn wait_seconds(seconds: f64) -> Result<Value, CliExit> {
    if !seconds.is_finite() || seconds < 0.0 {
        return Err(CliExit::new(
            ErrorCode::InvalidArguments,
            "--seconds must be a non-negative finite number",
            2,
        ));
    }
    let duration = Duration::from_secs_f64(seconds);
    thread::sleep(duration);
    Ok(json!({
        "condition": "seconds",
        "waitedMs": duration.as_millis(),
    }))
}

fn wait_for_app(cli: &Cli, config: &ComputerUseConfig, args: &WaitArgs) -> Result<Value, CliExit> {
    let target = wait_target(args);
    let condition = if args.frontmost {
        "frontmost"
    } else {
        "running"
    };
    let started = Instant::now();
    let deadline = started + Duration::from_millis(args.timeout_ms);
    let mut last_match = None;
    loop {
        let apps = list_apps(cli, config)?;
        match computer_use_core::match_app(&apps, &target) {
            Ok(app) => {
                last_match = Some(app.clone());
                if condition_met(&app, condition) {
                    return Ok(json!({
                        "condition": condition,
                        "app": app,
                        "waitedMs": started.elapsed().as_millis(),
                    }));
                }
            }
            Err(error) if error.code == ErrorCode::AmbiguousApp => {
                return Err(CliExit::from_error(error, 2));
            }
            Err(_) => {}
        }
        if Instant::now() >= deadline {
            return Err(CliExit::from_error(
                timeout_error(&target, condition, last_match.as_ref()),
                2,
            ));
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn wait_target(args: &WaitArgs) -> AppTargetSpec {
    if let Some(bundle_id) = &args.bundle_id {
        AppTargetSpec::bundle_id(bundle_id.clone())
    } else {
        AppTargetSpec::name(args.app.clone().unwrap_or_default())
    }
}

fn list_apps(cli: &Cli, config: &ComputerUseConfig) -> Result<Vec<AppInfo>, CliExit> {
    let data = daemon::request(
        config,
        cli.config.as_deref(),
        &cli.session,
        DaemonRequest::Apps,
    )?;
    data.get("apps")
        .cloned()
        .map(serde_json::from_value::<Vec<AppInfo>>)
        .transpose()
        .map_err(|error| {
            CliExit::new(
                ErrorCode::Io,
                format!("failed to parse app list: {error}"),
                1,
            )
        })
        .map(|apps| apps.unwrap_or_default())
}

fn condition_met(app: &AppInfo, condition: &str) -> bool {
    match condition {
        "frontmost" => app.frontmost,
        _ => app.running,
    }
}

fn timeout_error(
    target: &AppTargetSpec,
    condition: &str,
    last_match: Option<&AppInfo>,
) -> ErrorBody {
    let mut error = ErrorBody::new(
        ErrorCode::Timeout,
        format!(
            "Timed out waiting for app '{}' to become {condition}.",
            target.display()
        ),
    )
    .with_recovery("Check app name, permissions, or increase --timeout-ms.");
    if let Some(app) = last_match {
        error = error.with_suggestions(vec![AppSuggestion {
            name: app.name.clone(),
            bundle_id: app.bundle_id.clone(),
            path: app.path.clone(),
            running: app.running,
        }]);
    }
    error
}

fn invalid_wait(message: impl Into<String>) -> ErrorBody {
    ErrorBody::new(ErrorCode::InvalidArguments, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait_args() -> WaitArgs {
        WaitArgs {
            seconds: None,
            app: None,
            bundle_id: None,
            frontmost: false,
            running: false,
            timeout_ms: 1,
        }
    }

    #[test]
    fn wait_seconds_rejects_negative_values() {
        assert_eq!(
            wait_seconds(-0.1).expect_err("negative").error.code,
            ErrorCode::InvalidArguments
        );
    }

    #[test]
    fn validate_wait_requires_one_condition_shape() {
        let mut args = wait_args();
        assert_eq!(
            validate_wait_args(&args).expect_err("missing").code,
            ErrorCode::InvalidArguments
        );

        args.app = Some("TextEdit".to_string());
        assert_eq!(
            validate_wait_args(&args)
                .expect_err("missing condition")
                .code,
            ErrorCode::InvalidArguments
        );

        args.running = true;
        assert!(validate_wait_args(&args).is_ok());
    }

    #[test]
    fn timeout_error_uses_timeout_code_and_suggestion() {
        let app = AppInfo {
            name: "TextEdit".to_string(),
            bundle_id: "com.apple.TextEdit".to_string(),
            pid: None,
            running: false,
            frontmost: false,
            path: Some("/System/Applications/TextEdit.app".to_string()),
        };
        let error = timeout_error(&AppTargetSpec::name("TextEdit"), "frontmost", Some(&app));
        assert_eq!(error.code, ErrorCode::Timeout);
        assert_eq!(
            error.suggestions.expect("suggestion")[0].bundle_id,
            "com.apple.TextEdit"
        );
    }
}
