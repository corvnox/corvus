// SPDX-License-Identifier: GPL-3.0-or-later

//! Flattening, filtering, expansion and collapse for the file tree.

use std::path::Path;

use super::tree::FileTree;
use super::types::FileRow;

impl FileTree {
    /// Flattened rows of expanded directories filtered by name substring.
    #[must_use]
    pub fn rows(&self, filter: &str) -> Vec<FileRow> {
        let needle = filter.trim().to_ascii_lowercase();
        let mut out = Vec::new();
        self.walk(&self.root, 0, &needle, &mut out);
        out
    }

    /// Whether `path` is currently expanded.
    #[must_use]
    pub fn is_expanded(&self, path: &Path) -> bool {
        self.expanded.contains(path)
    }

    /// Expands a directory, loading its children lazily.
    pub fn expand(&mut self, path: &Path) -> Result<(), String> {
        if !path.starts_with(&self.root) || self.expanded.contains(path) {
            return Ok(());
        }
        let meta = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
        if meta.file_type().is_symlink() || !meta.is_dir() {
            return Ok(());
        }
        self.load_dir(path)?;
        self.expanded.insert(path.to_path_buf());
        Ok(())
    }

    /// Collapses a directory.
    pub fn collapse(&mut self, path: &Path) {
        self.expanded.remove(path);
    }

    /// Toggles a directory; returns `true` when it is expanded afterwards.
    pub fn toggle(&mut self, path: &Path) -> Result<bool, String> {
        if self.expanded.contains(path) {
            self.expanded.remove(path);
            return Ok(false);
        }
        self.expand(path)?;
        Ok(self.expanded.contains(path))
    }

    fn walk(&self, dir: &Path, depth: usize, needle: &str, out: &mut Vec<FileRow>) -> bool {
        let Some(children) = self.dirs.get(dir) else {
            return false;
        };
        let mut matched = false;
        for entry in children {
            let name_match = needle.is_empty() || entry.name.to_ascii_lowercase().contains(needle);
            let expanded = entry.is_dir && self.expanded.contains(&entry.path);
            if expanded {
                let mut sub = Vec::new();
                let child_match = self.walk(&entry.path, depth + 1, needle, &mut sub);
                if name_match || child_match {
                    out.push(FileRow {
                        entry: entry.clone(),
                        depth,
                    });
                    out.extend(sub);
                    matched = true;
                }
            } else if name_match {
                out.push(FileRow {
                    entry: entry.clone(),
                    depth,
                });
                matched = true;
            }
        }
        matched
    }
}
