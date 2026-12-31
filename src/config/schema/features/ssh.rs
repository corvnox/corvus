// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH helper and confirmation settings.

use serde::{Deserialize, Serialize};

/// SSH helper and confirmation settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SshConfig {
    /// Whether SSH management is available in the UI.
    pub enabled: bool,
    /// Optional helper binary name/path for availability detection.
    pub helper: Option<String>,
    /// Require explicit confirmation before connecting to a profile.
    pub require_confirmation: bool,
    /// Hide the SSH section when profiles/helper are unavailable.
    pub hide_when_unavailable: bool,
}

impl Default for SshConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            helper: None,
            require_confirmation: true,
            hide_when_unavailable: false,
        }
    }
}
