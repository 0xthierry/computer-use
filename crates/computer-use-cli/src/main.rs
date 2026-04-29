mod cli;

use clap::Parser;
use std::time::Instant;

use crate::cli::output::print_failure;
use crate::cli::{Cli, run};

fn main() {
    let started = Instant::now();
    let cli = Cli::parse();
    let json_output = cli.json;
    if let Err(exit) = run(cli, started) {
        print_failure(json_output, started, exit.error, exit.code);
    }
}
