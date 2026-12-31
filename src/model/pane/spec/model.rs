// SPDX-License-Identifier: GPL-3.0-or-later

//! PaneSpec struct, origin kind and constructors.

use std::path::PathBuf;

use crate::model::sanitize::sanitize_or;

/// Maximum profile/shell name length in bytes.
pub const MAX_NAME_BYTES: usize = 64;
/// Maximum program path length in bytes.
pub const MAX_PROGRAM_BYTES: usize = 1024;

/// Origin kind of a terminal pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionKind {
    /// Local shell or local profile.
    Local,
    /// SSH connection through the strict `corvnox-ssh` helper.
    Ssh,
}

/// Serializable terminal specification without secrets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaneSpec {
    /// Local or SSH origin.
    pub kind: SessionKind,
    /// Local working directory.
    pub cwd: Option<PathBuf>,
    /// SSH profile name (for `SessionKind::Ssh`).
    pub ssh_profile: Option<String>,
    /// Local shell profile name (for `SessionKind::Local`).
    pub shell_profile: Option<String>,
    /// Explicit program override for local sessions.
    pub program: Option<String>,
    /// Explicit argv arguments for local sessions.
    pub args: Vec<String>,
}

impl PaneSpec {
    /// Local shell pane rooted at `cwd`.
    #[must_use]
    pub fn local(cwd: Option<PathBuf>) -> Self {
        Self {
            kind: SessionKind::Local,
            cwd,
            ssh_profile: None,
            shell_profile: None,
            program: None,
            args: Vec::new(),
        }
    }

    /// Local shell-profile pane.
    #[must_use]
    pub fn profile(profile: String) -> Self {
        Self {
            kind: SessionKind::Local,
            cwd: None,
            ssh_profile: None,
            shell_profile: Some(sanitize_or(&profile, MAX_NAME_BYTES, "profile")),
            program: None,
            args: Vec::new(),
        }
    }

    /// SSH pane bound to a validated profile name (never auto-connects).
    #[must_use]
    pub fn ssh(profile: String) -> Self {
        Self {
            kind: SessionKind::Ssh,
            cwd: None,
            ssh_profile: Some(sanitize_or(&profile, MAX_NAME_BYTES, "ssh")),
            shell_profile: None,
            program: None,
            args: Vec::new(),
        }
    }
}
