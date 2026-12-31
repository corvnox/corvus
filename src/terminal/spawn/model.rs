// SPDX-License-Identifier: GPL-3.0-or-later

//! Spawn context, validation and SessionBridge invocation.

use corvnox_session::TerminalColors;
use window::session_bridge::SessionBridge;

use crate::error::CorvusError;
use crate::model::pane::{PaneSpec, SessionKind};
use crate::model::profile::ShellProfile;
use crate::ssh::SshStore;

/// Spawn parameters shared by workspace panes.
pub struct SpawnContext<'a> {
    /// Configured local shell profiles.
    pub profiles: &'a [ShellProfile],
    /// SSH profile store for strict connect previews.
    pub ssh: &'a SshStore,
    /// Initial terminal colors.
    pub colors: TerminalColors,
    /// Scrollback capacity for spawned terminals.
    pub scrollback_lines: usize,
}

/// Spawns a real Corvnox terminal for `spec` at the given grid size.
pub fn spawn_for(
    spec: &PaneSpec,
    cols: u16,
    rows: u16,
    context: &SpawnContext<'_>,
) -> Result<SessionBridge, CorvusError> {
    if !spec.is_valid() {
        return Err(CorvusError::Session("invalid pane spec".into()));
    }
    let (program, args, cwd) = match spec.kind {
        SessionKind::Ssh => super::command::ssh_command(spec, context)?,
        SessionKind::Local => super::command::local_command(spec, context)?,
    };
    if program.is_empty() || program.starts_with('-') || program.chars().any(char::is_control) {
        return Err(CorvusError::Session("invalid terminal program".into()));
    }
    if args.iter().any(|arg| arg.chars().any(char::is_control)) {
        return Err(CorvusError::Session(
            "control character in arguments".into(),
        ));
    }
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let cwd_text = cwd_to_text(cwd.as_deref())?;
    SessionBridge::spawn_configured(
        cols,
        rows,
        context.scrollback_lines,
        context.colors,
        &program,
        &arg_refs,
        cwd_text.as_deref(),
        &[],
    )
    .map_err(|error| CorvusError::Session(error.to_string()))
}

fn cwd_to_text(cwd: Option<&std::path::Path>) -> Result<Option<String>, CorvusError> {
    match cwd {
        None => Ok(None),
        Some(path) => {
            let raw = path
                .to_str()
                .ok_or_else(|| CorvusError::Session("cwd is not UTF-8".into()))?;
            if raw.is_empty() || raw.chars().any(char::is_control) {
                return Err(CorvusError::Session("invalid cwd".into()));
            }
            Ok(Some(raw.to_owned()))
        }
    }
}
