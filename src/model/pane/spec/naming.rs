// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane spec labels and validity checks.

use crate::model::sanitize::is_printable_text;

use super::model::{MAX_NAME_BYTES, MAX_PROGRAM_BYTES, PaneSpec, SessionKind};

impl PaneSpec {
    /// Label for sidebar, tabs and tooltips.
    #[must_use]
    pub fn label(&self) -> String {
        match self.kind {
            SessionKind::Ssh => self
                .ssh_profile
                .clone()
                .map(|name| format!("ssh:{name}"))
                .unwrap_or_else(|| String::from("ssh")),
            SessionKind::Local => self
                .shell_profile
                .clone()
                .or_else(|| self.program.clone())
                .unwrap_or_else(|| String::from("shell")),
        }
    }

    /// Validates local spec bounds and program safety.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let program_ok = self.program.as_deref().is_none_or(|program| {
            !program.is_empty()
                && program.len() <= MAX_PROGRAM_BYTES
                && is_printable_text(program)
                && !program.starts_with('-')
        });
        let args_ok = self.args.len() <= 64
            && self
                .args
                .iter()
                .all(|arg| arg.len() <= MAX_PROGRAM_BYTES && !arg.chars().any(char::is_control));
        let profile_ok = self
            .ssh_profile
            .as_deref()
            .is_none_or(|name| !name.is_empty() && name.len() <= MAX_NAME_BYTES);
        match self.kind {
            SessionKind::Ssh => self.ssh_profile.is_some() && profile_ok,
            SessionKind::Local => program_ok && args_ok && profile_ok,
        }
    }
}
