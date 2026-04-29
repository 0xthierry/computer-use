use computer_use_core::{ErrorBody, ErrorCode};
use serde_json::{Value, json};
use std::io::Read;
use std::process::Command as ProcessCommand;
use std::time::Instant;

use super::output::{CliExit, print_value};
use super::schema::{BatchArgs, Cli};

pub(crate) fn handle_batch(cli: &Cli, args: &BatchArgs, started: Instant) -> Result<(), CliExit> {
    let commands = batch_commands(args)?;
    let mut results = Vec::new();
    let mut stopped_on_failure = false;
    let stop_on_failure = args.bail || !args.continue_on_error;
    for command in commands {
        let result = run_batch_command(cli, &command)?;
        let failed = !result.success;
        results.push(result.into_json(command));
        if failed && stop_on_failure {
            stopped_on_failure = true;
            break;
        }
    }
    print_value(
        cli.json,
        json!({
            "results": results,
            "stoppedOnFailure": stopped_on_failure,
        }),
        started,
    )
}

fn batch_commands(args: &BatchArgs) -> Result<Vec<Vec<String>>, CliExit> {
    if args.json_stdin {
        let mut input = String::new();
        std::io::stdin()
            .read_to_string(&mut input)
            .map_err(io_exit)?;
        return parse_json_batch(&input).map_err(arg_exit);
    }
    args.commands
        .iter()
        .map(|command| split_command(command).map_err(arg_exit))
        .collect()
}

struct BatchCommandResult {
    success: bool,
    data: Option<Value>,
    error: Option<Value>,
}

impl BatchCommandResult {
    fn into_json(self, command: Vec<String>) -> Value {
        let mut value = json!({
            "command": command.join(" "),
            "argv": command,
            "success": self.success,
        });
        if let Some(object) = value.as_object_mut() {
            if let Some(data) = self.data {
                object.insert("data".to_string(), data);
            }
            if let Some(error) = self.error {
                object.insert("error".to_string(), error);
            }
        }
        value
    }
}

fn run_batch_command(cli: &Cli, args: &[String]) -> Result<BatchCommandResult, CliExit> {
    let exe = std::env::current_exe().map_err(io_exit)?;
    let mut command = ProcessCommand::new(exe);
    command.arg("--session").arg(&cli.session);
    if let Some(config) = &cli.config {
        command.arg("--config").arg(config);
    }
    command.args(args);
    if !args.iter().any(|arg| arg == "--json") {
        command.arg("--json");
    }
    let output = command.output().map_err(io_exit)?;
    let bytes = if output.status.success() {
        &output.stdout
    } else {
        &output.stderr
    };
    let value = parse_child_json(bytes)?;
    Ok(BatchCommandResult {
        success: value
            .get("success")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        data: value.get("data").cloned(),
        error: value.get("error").cloned(),
    })
}

fn parse_child_json(bytes: &[u8]) -> Result<Value, CliExit> {
    serde_json::from_slice(bytes).map_err(|error| {
        CliExit::new(
            ErrorCode::Io,
            format!("batch child did not emit JSON: {error}"),
            1,
        )
    })
}

fn parse_json_batch(input: &str) -> Result<Vec<Vec<String>>, ErrorBody> {
    let value: Value = serde_json::from_str(input).map_err(|error| {
        ErrorBody::new(
            ErrorCode::InvalidArguments,
            format!("invalid JSON batch: {error}"),
        )
    })?;
    let array = value.as_array().ok_or_else(|| {
        ErrorBody::new(ErrorCode::InvalidArguments, "JSON batch must be an array")
    })?;
    array.iter().map(json_batch_item).collect()
}

fn json_batch_item(value: &Value) -> Result<Vec<String>, ErrorBody> {
    if let Some(text) = value.as_str() {
        return split_command(text);
    }
    let Some(items) = value.as_array() else {
        return Err(ErrorBody::new(
            ErrorCode::InvalidArguments,
            "batch items must be strings or string arrays",
        ));
    };
    items
        .iter()
        .map(|item| {
            item.as_str().map(ToOwned::to_owned).ok_or_else(|| {
                ErrorBody::new(
                    ErrorCode::InvalidArguments,
                    "batch argv items must be strings",
                )
            })
        })
        .collect()
}

fn split_command(command: &str) -> Result<Vec<String>, ErrorBody> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut quote = None;
    for ch in command.chars() {
        match (quote, ch) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => current.push(c),
            (None, '\'' | '"') => quote = Some(ch),
            (None, c) if c.is_whitespace() => push_arg(&mut args, &mut current),
            (None, c) => current.push(c),
        }
    }
    if quote.is_some() {
        return Err(ErrorBody::new(
            ErrorCode::InvalidArguments,
            "unterminated quote in batch command",
        ));
    }
    push_arg(&mut args, &mut current);
    Ok(args)
}

fn push_arg(args: &mut Vec<String>, current: &mut String) {
    if !current.is_empty() {
        args.push(std::mem::take(current));
    }
}

fn arg_exit(error: ErrorBody) -> CliExit {
    CliExit::from_error(error, 2)
}

fn io_exit(error: std::io::Error) -> CliExit {
    CliExit::new(ErrorCode::Io, error.to_string(), 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_command_handles_quotes() {
        assert_eq!(
            split_command("open TextEdit").expect("split"),
            vec!["open", "TextEdit"]
        );
        assert_eq!(
            split_command("type @e1 'hello world'").expect("split"),
            vec!["type", "@e1", "hello world"]
        );
    }

    #[test]
    fn parse_json_batch_accepts_argv_arrays() {
        let parsed = parse_json_batch("[[\"doctor\",\"--json\"], \"config path\"]").expect("batch");
        assert_eq!(parsed[0], vec!["doctor", "--json"]);
        assert_eq!(parsed[1], vec!["config", "path"]);
    }
}
