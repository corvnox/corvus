// SPDX-License-Identifier: GPL-3.0-or-later

//! Argument parsing and path validation for Corvus.

use std::path::PathBuf;

use crate::error::CorvusError;

use super::options::CliOptions;

/// Maximum accepted path argument length in bytes.
pub(super) const MAX_PATH_BYTES: usize = 4096;

impl CliOptions {
    /// Parses process arguments (without argv[0]).
    pub fn parse(args: &[String]) -> Result<Self, CorvusError> {
        let mut options = Self::default();
        let mut iter = args.iter();
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--smoke" => options.smoke = true,
                "--help" | "-h" => options.help = true,
                "--version" | "-V" => options.version = true,
                "--config" => options.config = take_path(&mut iter, "--config")?,
                "--state" => options.state = take_path(&mut iter, "--state")?,
                "--open" => options.open_dir = take_path(&mut iter, "--open")?,
                other => {
                    if let Some(value) = other.strip_prefix("--config=") {
                        options.config = Some(validate_path("--config", value)?);
                    } else if let Some(value) = other.strip_prefix("--state=") {
                        options.state = Some(validate_path("--state", value)?);
                    } else if let Some(value) = other.strip_prefix("--open=") {
                        options.open_dir = Some(validate_path("--open", value)?);
                    } else {
                        return Err(CorvusError::Usage(format!("unknown argument {other:?}")));
                    }
                }
            }
        }
        Ok(options)
    }
}

fn take_path<'a>(
    iter: &mut impl Iterator<Item = &'a String>,
    flag: &str,
) -> Result<Option<PathBuf>, CorvusError> {
    let value = iter
        .next()
        .ok_or_else(|| CorvusError::Usage(format!("{flag} requires a path")))?;
    validate_path(flag, value).map(Some)
}

fn validate_path(flag: &str, value: &str) -> Result<PathBuf, CorvusError> {
    if value.is_empty() {
        return Err(CorvusError::Usage(format!(
            "{flag} requires a non-empty path"
        )));
    }
    if value.len() > MAX_PATH_BYTES {
        return Err(CorvusError::Usage(format!(
            "{flag} path exceeds {MAX_PATH_BYTES} bytes"
        )));
    }
    if value.chars().any(char::is_control) {
        return Err(CorvusError::Usage(format!(
            "{flag} path must not contain control characters"
        )));
    }
    Ok(PathBuf::from(value))
}
