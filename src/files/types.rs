// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared file tree, preview and limit types.

use std::path::PathBuf;

/// Bounds applied to file tree loads, previews and indexing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileLimits {
    /// Include dot-prefixed entries.
    pub show_hidden: bool,
    /// Maximum directory depth.
    pub max_depth: usize,
    /// Maximum entries loaded across the tree/index.
    pub max_entries: usize,
    /// Maximum preview bytes read from a file.
    pub preview_max_bytes: usize,
    /// Maximum preview lines rendered.
    pub preview_max_lines: usize,
}

impl Default for FileLimits {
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

/// One cached directory entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    /// Display name (sanitized, no control characters).
    pub name: String,
    /// Canonical path inside the tree root.
    pub path: PathBuf,
    /// Whether the entry is a directory.
    pub is_dir: bool,
}

/// One flattened tree row with indentation depth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileRow {
    /// Entry metadata.
    pub entry: FileEntry,
    /// Indentation depth from root (0 = top level).
    pub depth: usize,
}

/// Preview content kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewKind {
    /// UTF-8 text (bounded lines).
    Text,
    /// Binary content (metadata only).
    Binary,
}

/// Bounded read-only file preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewData {
    /// Canonical path inside the tree root.
    pub path: PathBuf,
    /// File size in bytes.
    pub size: u64,
    /// Content kind.
    pub kind: PreviewKind,
    /// Bounded sanitized text lines (empty for binary).
    pub lines: Vec<String>,
    /// Whether bytes or lines were truncated.
    pub truncated: bool,
    /// Total lines observed in the read prefix.
    pub total_lines: usize,
}
