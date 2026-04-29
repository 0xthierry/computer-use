use computer_use_core::{ComputerUseConfig, ErrorCode};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;
use std::time::Instant;

use super::output::{CliExit, print_value};
use super::schema::Cli;

pub(crate) fn handle_install(
    cli: &Cli,
    config: &ComputerUseConfig,
    started: Instant,
) -> Result<(), CliExit> {
    let helper = build_dev_helper()?;
    let installed = install_helper_bundle(&helper, &config.helper_path)?;
    print_value(
        cli.json,
        json!({ "helper": installed, "source": helper }),
        started,
    )
}

fn build_dev_helper() -> Result<PathBuf, CliExit> {
    let root = std::env::current_dir().map_err(io_exit)?;
    let script = root.join("scripts/build-helper-swiftc.sh");
    if !script.exists() {
        return Err(CliExit::new(
            ErrorCode::HelperUnavailable,
            format!("{} does not exist", script.display()),
            1,
        ));
    }
    let output = ProcessCommand::new(&script)
        .current_dir(&root)
        .output()
        .map_err(io_exit)?;
    if !output.status.success() {
        return Err(CliExit::new(
            ErrorCode::HelperUnavailable,
            String::from_utf8_lossy(&output.stderr),
            1,
        ));
    }
    Ok(root.join("target/helper/ComputerUseHelper"))
}

fn install_helper_bundle(helper: &Path, bundle: &Path) -> Result<String, CliExit> {
    let macos = bundle.join("Contents/MacOS");
    let resources = bundle.join("Contents/Resources");
    std::fs::create_dir_all(&macos)
        .and_then(|()| std::fs::create_dir_all(&resources))
        .map_err(io_exit)?;
    std::fs::copy(helper, macos.join("ComputerUseHelper")).map_err(io_exit)?;
    std::fs::copy(
        "helper/ComputerUseHelper/Resources/Info.plist",
        bundle.join("Contents/Info.plist"),
    )
    .map_err(io_exit)?;
    Ok(bundle.to_string_lossy().into_owned())
}

fn io_exit(error: std::io::Error) -> CliExit {
    CliExit::new(ErrorCode::Io, error.to_string(), 1)
}
