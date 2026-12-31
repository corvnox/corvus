// SPDX-License-Identifier: GPL-3.0-or-later

//! Local shell/profile launcher config entry.

use serde::{Deserialize, Serialize};

/// Local shell/profile launcher entry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileConfig {
    /// Display and lookup name.
    pub name: String,
    /// Program path or name (never interpreted by a shell).
    pub program: String,
    /// Explicit argv arguments.
    #[serde(default)]
    pub args: Vec<String>,
    /// Optional working directory.
    #[serde(default)]
    pub cwd: Option<String>,
}
