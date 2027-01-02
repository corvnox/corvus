// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded on-demand workspace index for quick-open files and folders.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::types::FileLimits;

const MAX_INDEX_ENTRIES: usize = 1000;
const INDEX_TIME_BUDGET: Duration = Duration::from_millis(80);

/// One indexed workspace entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexEntry {
    /// Canonical path inside the workspace root.
    pub path: PathBuf,
    /// Whether the entry is a directory.
    pub is_dir: bool,
}

/// Cached bounded index of the active workspace folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceIndex {
    /// Canonical workspace root.
    pub root: PathBuf,
    /// Indexed entries (bounded).
    pub entries: Vec<IndexEntry>,
    /// Whether entry/depth/time limits truncated the index.
    pub truncated: bool,
}

/// Builds a bounded, symlink-free index of `root` with a time budget.
pub fn build_index(root: &Path, limits: &FileLimits) -> Result<WorkspaceIndex, String> {
    let canonical = std::fs::canonicalize(root).map_err(|error| error.to_string())?;
    let meta = std::fs::metadata(&canonical).map_err(|error| error.to_string())?;
    if !meta.is_dir() {
        return Err("path is not a folder".into());
    }
    let cap = limits.max_entries.min(MAX_INDEX_ENTRIES);
    let started = Instant::now();
    let mut entries = Vec::new();
    let mut truncated = false;
    let mut stack = vec![(canonical.clone(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        if started.elapsed() >= INDEX_TIME_BUDGET {
            truncated = true;
            break;
        }
        let Ok(iter) = std::fs::read_dir(&dir) else {
            continue;
        };
        for item in iter.flatten() {
            if entries.len() >= cap || started.elapsed() >= INDEX_TIME_BUDGET {
                truncated = true;
                break;
            }
            let path = item.path();
            let name = item.file_name().to_string_lossy().into_owned();
            if name.is_empty() || name.len() > 255 || name.chars().any(char::is_control) {
                continue;
            }
            if !limits.show_hidden && name.starts_with('.') {
                continue;
            }
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            let Ok(canonical_path) = std::fs::canonicalize(&path) else {
                continue;
            };
            if !canonical_path.starts_with(&canonical) {
                continue;
            }
            let is_dir = meta.is_dir();
            entries.push(IndexEntry {
                path: canonical_path.clone(),
                is_dir,
            });
            if is_dir && depth + 1 < limits.max_depth {
                stack.push((canonical_path, depth + 1));
            }
        }
    }
    Ok(WorkspaceIndex {
        root: canonical,
        entries,
        truncated,
    })
}
