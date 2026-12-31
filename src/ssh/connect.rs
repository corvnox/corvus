// SPDX-License-Identifier: GPL-3.0-or-later

//! Strict SSH invocation preview built through the `corvnox-ssh` library.

use std::path::PathBuf;

use corvnox_ssh::{Profile, build_invocation};

use super::error::SshError;

/// Preview of the strict system `ssh` invocation (never executed here).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshConnect {
    /// SSH executable path or name.
    pub program: String,
    /// Strict argument vector including `--` and destination.
    pub args: Vec<String>,
    /// Optional validated local working directory.
    pub cwd: Option<PathBuf>,
    /// Sanitized host for confirmation display.
    pub host: String,
}

/// Builds a connect preview through `corvnox-ssh` strict argument assembly.
pub fn preview(profile: &Profile) -> Result<SshConnect, SshError> {
    let invocation =
        build_invocation(profile).map_err(|error| SshError::Invalid(error.to_string()))?;
    let program = invocation
        .program()
        .to_str()
        .ok_or_else(|| SshError::Invalid("non-UTF-8 ssh program".into()))?
        .to_owned();
    if program.is_empty() || program.chars().any(char::is_control) {
        return Err(SshError::HelperUnavailable("invalid ssh program".into()));
    }
    let mut args = Vec::with_capacity(invocation.args().len());
    for arg in invocation.args() {
        let value = arg
            .to_str()
            .ok_or_else(|| SshError::Invalid("non-UTF-8 ssh argument".into()))?;
        if value.chars().any(char::is_control) {
            return Err(SshError::Invalid(
                "control character in ssh argument".into(),
            ));
        }
        args.push(value.to_owned());
    }
    Ok(SshConnect {
        program,
        args,
        cwd: invocation.cwd().map(PathBuf::from),
        host: crate::model::sanitize::sanitize_or(&profile.host, 64, "host"),
    })
}

/// Human-readable argv preview for the confirmation dialog.
#[must_use]
pub fn preview_line(connect: &SshConnect) -> String {
    let mut line = connect.program.clone();
    for arg in &connect.args {
        line.push(' ');
        line.push_str(arg);
    }
    let max = 320usize;
    if line.len() > max {
        let mut end = max;
        while !line.is_char_boundary(end) {
            end -= 1;
        }
        line.truncate(end);
        line.push('…');
    }
    line
}
