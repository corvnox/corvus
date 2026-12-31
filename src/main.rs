// SPDX-License-Identifier: GPL-3.0-or-later

//! Entry point for the Corvus terminal session manager app.

use corvus::cli::CliOptions;
use corvus::{AppOptions, CorvusError};

fn main() {
    if let Err(error) = run() {
        eprintln!("corvus: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), CorvusError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = CliOptions::parse(&args)?;
    if options.help {
        print!("{}", CliOptions::help());
        return Ok(());
    }
    if options.version {
        print!("{}", CliOptions::version());
        return Ok(());
    }
    corvus::run(AppOptions {
        smoke: options.smoke,
        config: options.config,
        state: options.state,
        open_dir: options.open_dir,
    })
}
