// SPDX-License-Identifier: GPL-3.0-or-later

//! File tree, preview and workspace indexing bounds.

use serde::{Deserialize, Serialize};

/// File tree/preview limits and hidden-file visibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FilesConfig {
    /// Include dot-prefixed entries when true.
    pub show_hidden: bool,
    /// Maximum directory traversal depth.
    pub max_depth: u32,
    /// Maximum entries loaded across the tree/index.
    pub max_entries: u32,
    /// Maximum preview bytes read from a file.
    pub preview_max_bytes: u32,
    /// Maximum preview lines rendered.
    pub preview_max_lines: u32,
}

impl Default for FilesConfig {
    fn default() -> Self {
        Self {
            show_hidden: false,
            max_depth: 16,
            max_entries: 2000,
            preview_max_bytes: 64 * 1024,
            preview_max_lines: 400,
        }
    }
}
