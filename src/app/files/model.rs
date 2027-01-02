// SPDX-License-Identifier: GPL-3.0-or-later

//! Files panel state and picker modes.

use crate::files::{FileTree, PreviewData};

/// Files panel interaction mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilesMode {
    /// Browse tree and preview files.
    Browse,
    /// Pick a folder (in-app fallback for the native picker).
    PickFolder,
    /// Pick a file (in-app fallback for the native picker).
    PickFile,
}

/// Open workspace files panel with lazy tree and preview.
pub struct FilesPanelState {
    /// Lazy root-confined file tree.
    pub tree: FileTree,
    /// Current picker/browse mode.
    pub mode: FilesMode,
    /// Filter query string.
    pub filter: String,
    /// Selected flattened row index.
    pub selected: usize,
    /// Currently loaded preview.
    pub preview: Option<PreviewData>,
    /// Preview scroll offset in lines.
    pub scroll: usize,
}
