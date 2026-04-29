use computer_use_core::{ComputerUseConfig, ErrorBody, RpcRequest, RpcResponse};
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use crate::cli::output::CliExit;

use super::state::DaemonState;
use super::util::{helper_error, io_exit, parse_error};

pub(crate) fn run_server(config: ComputerUseConfig, socket: PathBuf) -> Result<(), CliExit> {
    prepare_socket(&socket)?;
    let listener = UnixListener::bind(&socket).map_err(io_exit)?;
    listener.set_nonblocking(true).map_err(io_exit)?;
    let helper = config.resolve_helper_executable();
    let idle = Duration::from_millis(config.idle_timeout_ms);
    let mut state = DaemonState::new(config, helper);
    let mut last_active = Instant::now();

    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                last_active = Instant::now();
                handle_connection(stream, &mut state);
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if last_active.elapsed() > idle {
                    let _ = fs::remove_file(&socket);
                    return Ok(());
                }
                thread::sleep(Duration::from_millis(50));
            }
            Err(error) => return Err(io_exit(error)),
        }
    }
}

fn handle_connection(mut stream: UnixStream, state: &mut DaemonState) {
    let _ = stream.set_nonblocking(false);
    let response = match read_request(&stream) {
        Ok(rpc) => response_for(rpc.id, state.handle(rpc)),
        Err(error) => response_for(0, Err(error)),
    };
    let _ = write_json_line(&mut stream, &response);
}

fn response_for(id: u64, result: Result<Value, ErrorBody>) -> RpcResponse {
    match result {
        Ok(data) => RpcResponse {
            id,
            success: true,
            data: Some(data),
            error: None,
        },
        Err(error) => RpcResponse {
            id,
            success: false,
            data: None,
            error: Some(error),
        },
    }
}

fn read_request(stream: &UnixStream) -> Result<RpcRequest, ErrorBody> {
    let mut reader = BufReader::new(
        stream
            .try_clone()
            .map_err(|error| helper_error(error.to_string()))?,
    );
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .map_err(|error| helper_error(error.to_string()))?;
    serde_json::from_str(&line).map_err(parse_error)
}

fn write_json_line<T: Serialize>(stream: &mut UnixStream, value: &T) -> std::io::Result<()> {
    let line = serde_json::to_string(value).map_err(std::io::Error::other)?;
    stream.write_all(line.as_bytes())?;
    stream.write_all(b"\n")
}

fn prepare_socket(socket: &Path) -> Result<(), CliExit> {
    if let Some(parent) = socket.parent() {
        fs::create_dir_all(parent).map_err(io_exit)?;
    }
    if socket.exists() {
        fs::remove_file(socket).map_err(io_exit)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn response_for_error_preserves_code() {
        let response = response_for(1, Err(super::super::util::stale_ref()));
        assert!(!response.success);
        assert_eq!(
            response.error.expect("error").code,
            computer_use_core::ErrorCode::StaleRef
        );
    }
}
