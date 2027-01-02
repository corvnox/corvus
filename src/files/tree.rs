// SPDX-License-Identifier: GPL-3.0-or-later

//! Lazy, root-confined directory tree with symlink and depth filtering.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::types::{FileEntry, FileLimits};

/// Workspace-scoped file tree with cached directory children.
pub struct FileTree {
    pub(super) root: PathBuf,
    pub(super) limits: FileLimits,
    pub(super) expanded: BTreeSet<PathBuf>,
    pub(super) dirs: BTreeMap<PathBuf, Vec<FileEntry>>,
    pub(super) total: usize,
    /// Whether entry limits truncated the tree.
    pub truncated: bool,
}

impl FileTree {
    /// Opens a canonical workspace root and loads its first level.
    pub fn open(root: &Path, limits: FileLimits) -> Result<Self, String> {
        let canonical = std::fs::canonicalize(root).map_err(|error| error.to_string())?;
        let meta = std::fs::metadata(&canonical).map_err(|error| error.to_string())?;
        if !meta.is_dir() {
            return Err("path is not a folder".into());
        }
        let mut tree = Self {
            root: canonical.clone(),
            limits,
            expanded: BTreeSet::new(),
            dirs: BTreeMap::new(),
            total: 0,
            truncated: false,
        };
        tree.expanded.insert(canonical.clone());
        tree.load_dir(&canonical)?;
        Ok(tree)
    }

    /// Canonical tree root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    pub(super) fn depth_of(&self, path: &Path) -> usize {
        path.strip_prefix(&self.root)
            .map(|rest| rest.components().count())
            .unwrap_or(0)
    }
}
