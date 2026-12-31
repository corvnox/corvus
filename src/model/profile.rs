// SPDX-License-Identifier: GPL-3.0-or-later

//! Local shell profile definitions loaded from Corvus config.

use std::path::PathBuf;

use crate::model::pane::MAX_PROGRAM_BYTES;
use crate::model::sanitize::{sanitize_or, sanitize_text};

/// Maximum local shell profiles.
pub const MAX_PROFILES: usize = 32;
/// Maximum profile name characters.
pub const MAX_PROFILE_NAME_CHARS: usize = 32;
/// Maximum profile arguments.
pub const MAX_PROFILE_ARGS: usize = 32;

/// A named local shell/profile launcher without shell interpolation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellProfile {
    /// Display and lookup name.
    pub name: String,
    /// Program path or name.
    pub program: String,
    /// Explicit argv arguments.
    pub args: Vec<String>,
    /// Optional working directory.
    pub cwd: Option<PathBuf>,
}

impl ShellProfile {
    /// Builds a validated profile, normalizing the name.
    #[must_use]
    pub fn new(name: &str, program: &str, args: Vec<String>, cwd: Option<PathBuf>) -> Option<Self> {
        let name = sanitize_or(name, MAX_PROFILE_NAME_CHARS, "profile");
        let program = program.trim().to_owned();
        let valid = !program.is_empty()
            && program.len() <= MAX_PROGRAM_BYTES
            && !program.starts_with('-')
            && !program.chars().any(char::is_control)
            && args.len() <= MAX_PROFILE_ARGS
            && args
                .iter()
                .all(|arg| arg.len() <= MAX_PROGRAM_BYTES && !arg.chars().any(char::is_control));
        let cwd = cwd.filter(|path| {
            path.to_str()
                .is_some_and(|raw| !raw.is_empty() && !raw.chars().any(char::is_control))
        });
        valid.then_some(Self {
            name: sanitize_text(&name, MAX_PROFILE_NAME_CHARS)?,
            program,
            args,
            cwd,
        })
    }
}
