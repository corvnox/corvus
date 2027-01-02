// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded file tree, preview and workspace index (std::fs only).

mod index;
mod load;
mod preview;
mod rows;
mod tree;
mod types;

pub use index::{IndexEntry, WorkspaceIndex, build_index};
pub use preview::{load_preview, preview_path};
pub use tree::FileTree;
pub use types::{FileEntry, FileLimits, FileRow, PreviewData, PreviewKind};
