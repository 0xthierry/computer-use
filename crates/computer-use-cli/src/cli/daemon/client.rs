use computer_use_core::{ComputerUseConfig, DaemonRequest, ErrorCode, RpcRequest, RpcResponse};
use serde_json::{Value, json};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command as ProcessCommand, Stdio};
use std::thread;
use std::time::Duration;

use crate::cli::output::CliExit;

use super::util::{exit_for, io_exit};

pub(crate) fn request(
    config: &ComputerUseConfig,
    config_path: Option<&Path>,
    session: &str,
    request: DaemonRequest,
) -> Result<Value, CliExit> {
    let socket = &config.daemon_socket;
    if connect(socket).is_err() {
        start_daemon(config, config_path)?;
    }
    let mut stream = wait_for_stream(socket)?;
    let rpc = RpcRequest {
        id: 1,
        session: session.to_string(),
        request,
    };
    write_json_line(&mut stream, &rpc).map_err(io_exit)?;
    response_data(read_response(stream).map_err(io_exit)?)
}

fn response_data(response: RpcResponse) -> Result<Value, CliExit> {
    match (response.success, response.data, response.error) {
        (true, Some(data), _) => Ok(data),
        (true, None, _) => Ok(json!({})),
        (false, _, Some(error)) => Err(CliExit::from_error(error.clone(), exit_for(&error))),
        (false, _, None) => Err(CliExit::new(
            ErrorCode::HelperUnavailable,
            "daemon returned an error without an error body",
            1,
        )),
    }
}

fn start_daemon(config: &ComputerUseConfig, config_path: Option<&Path>) -> Result<(), CliExit> {
    if let Some(parent) = config.daemon_socket.parent() {
        fs::create_dir_all(parent).map_err(io_exit)?;
    }
    if config.daemon_socket.exists() && connect(&config.daemon_socket).is_err() {
        fs::remove_file(&config.daemon_socket).map_err(io_exit)?;
    }
    let exe = std::env::current_exe().map_err(io_exit)?;
    let mut command = ProcessCommand::new(exe);
    if let Some(path) = config_path {
        command.arg("--config").arg(path);
    }
    command
        .arg("__daemon")
        .arg("--socket")
        .arg(&config.daemon_socket);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command.spawn().map_err(io_exit)?;
    Ok(())
}

fn wait_for_stream(socket: &Path) -> Result<UnixStream, CliExit> {
    for _ in 0..50 {
        match connect(socket) {
            Ok(stream) => return Ok(stream),
            Err(_) => thread::sleep(Duration::from_millis(100)),
        }
    }
    Err(CliExit::new(
        ErrorCode::HelperUnavailable,
        "daemon did not start",
        1,
    ))
}

fn connect(socket: &Path) -> std::io::Result<UnixStream> {
    UnixStream::connect(socket)
}

fn read_response(stream: UnixStream) -> std::io::Result<RpcResponse> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    serde_json::from_str(&line).map_err(std::io::Error::other)
}

fn write_json_line<T: serde::Serialize>(stream: &mut UnixStream, value: &T) -> std::io::Result<()> {
    let line = serde_json::to_string(value).map_err(std::io::Error::other)?;
    stream.write_all(line.as_bytes())?;
    stream.write_all(b"\n")
}
