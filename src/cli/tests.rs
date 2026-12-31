// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use super::parse::MAX_PATH_BYTES;
use super::*;
use crate::error::CorvusError;

fn parse(args: &[&str]) -> Result<CliOptions, CorvusError> {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    CliOptions::parse(&args)
}

#[test]
fn parses_flags_and_equals_forms() {
    assert_eq!(parse(&[]).expect("empty"), CliOptions::default());
    let options = parse(&["--smoke", "--config=/tmp/c.toml", "--open", "/tmp"]).expect("ok");
    assert!(options.smoke);
    assert_eq!(options.config, Some(PathBuf::from("/tmp/c.toml")));
    assert_eq!(options.open_dir, Some(PathBuf::from("/tmp")));
}

#[test]
fn rejects_bad_paths_and_unknown_arguments() {
    assert!(matches!(parse(&["--config"]), Err(CorvusError::Usage(_))));
    assert!(matches!(
        parse(&["--state", ""]),
        Err(CorvusError::Usage(_))
    ));
    assert!(matches!(
        parse(&["--open", "bad\npath"]),
        Err(CorvusError::Usage(_))
    ));
    let long = "x".repeat(MAX_PATH_BYTES + 1);
    assert!(matches!(
        parse(&["--config", &long]),
        Err(CorvusError::Usage(_))
    ));
    assert!(matches!(parse(&["--nope"]), Err(CorvusError::Usage(_))));
}

#[test]
fn help_and_version_describe_cli() {
    assert!(CliOptions::help().contains("--smoke"));
    assert!(CliOptions::version().starts_with("corvus "));
}
