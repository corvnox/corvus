// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH helper detection and panel visibility fallback.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::config::SshConfig;

/// Default optional external helper binary name.
pub const DEFAULT_HELPER: &str = "corvnox-ssh";

/// Resolves the configured helper name or default.
#[must_use]
pub fn helper_name(config: &SshConfig) -> &str {
    config.helper.as_deref().unwrap_or(DEFAULT_HELPER)
}

/// Detects whether a helper executable exists (never executes it).
#[must_use]
pub fn detect_helper(name: &str) -> Option<PathBuf> {
    if name.is_empty() || name.chars().any(char::is_control) {
        return None;
    }
    if name.contains('/') {
        let path = PathBuf::from(name);
        return is_executable(&path).then_some(path);
    }
    let paths = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&paths) {
        let candidate = dir.join(name);
        if is_executable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn is_executable(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
}

/// Whether SSH UI should be visible given config, profile count and helper.
#[must_use]
pub fn ssh_visible(config: &SshConfig, profile_count: usize, helper: Option<&Path>) -> bool {
    if !config.enabled {
        return false;
    }
    if helper.is_some() {
        return true;
    }
    if config.hide_when_unavailable {
        false
    } else {
        profile_count > 0
    }
}
