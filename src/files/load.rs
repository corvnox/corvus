// SPDX-License-Identifier: GPL-3.0-or-later

//! Directory loading with symlink, escape, hidden and bound filtering.

use std::path::Path;

use super::tree::FileTree;
use super::types::FileEntry;

const MAX_PER_DIR: usize = 256;

impl FileTree {
    pub(super) fn load_dir(&mut self, dir: &Path) -> Result<(), String> {
        if self.dirs.contains_key(dir) {
            return Ok(());
        }
        let depth = self.depth_of(dir);
        let mut entries = Vec::new();
        if depth < self.limits.max_depth {
            let iter = std::fs::read_dir(dir).map_err(|error| error.to_string())?;
            for item in iter.flatten() {
                if entries.len() >= MAX_PER_DIR || self.total >= self.limits.max_entries {
                    self.truncated = true;
                    break;
                }
                let path = item.path();
                let name = item.file_name().to_string_lossy().into_owned();
                if !valid_name(&name) {
                    continue;
                }
                if !self.limits.show_hidden && name.starts_with('.') {
                    continue;
                }
                let Ok(meta) = std::fs::symlink_metadata(&path) else {
                    continue;
                };
                if meta.file_type().is_symlink() {
                    continue;
                }
                let Ok(canonical) = std::fs::canonicalize(&path) else {
                    continue;
                };
                if !canonical.starts_with(&self.root) {
                    continue;
                }
                entries.push(FileEntry {
                    name,
                    path: canonical,
                    is_dir: meta.is_dir(),
                });
                self.total = self.total.saturating_add(1);
            }
        }
        entries.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                .then_with(|| a.name.cmp(&b.name))
        });
        self.dirs.insert(dir.to_path_buf(), entries);
        Ok(())
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name
            .chars()
            .any(|ch| ch.is_control() || ch == '/' || ch == '\\')
}
