// SPDX-License-Identifier: GPL-3.0-or-later

//! Files panel preview loading and selected-entry helpers.

use std::path::Path;

use crate::app::state::CorvusApp;
use crate::files::{FileEntry, load_preview};
use crate::i18n::keys;

impl CorvusApp {
    /// Loads a bounded preview for `path` into the open panel.
    pub fn files_load_preview(&mut self, path: &Path) {
        let Some(root) = self
            .files
            .as_ref()
            .map(|panel| panel.tree.root().to_path_buf())
        else {
            return;
        };
        let limits = self.file_limits();
        match load_preview(&root, path, &limits) {
            Ok(preview) => {
                if let Some(panel) = self.files.as_mut() {
                    panel.preview = Some(preview);
                    panel.scroll = 0;
                }
            }
            Err(error) => {
                self.notice = Some(self.trf(keys::files::NOTICE_OPEN_FAILED, &[("error", &error)]));
            }
        }
        self.dirty = true;
    }

    /// Selected flattened row entry, if any.
    #[must_use]
    pub fn files_selected_entry(&self) -> Option<FileEntry> {
        let panel = self.files.as_ref()?;
        let rows = panel.tree.rows(&panel.filter);
        let index = panel.selected.min(rows.len().saturating_sub(1));
        rows.get(index).map(|row| row.entry.clone())
    }

    /// Selected file path from the preview or current row.
    #[must_use]
    pub fn files_selected_file(&self) -> Option<std::path::PathBuf> {
        let panel = self.files.as_ref()?;
        if let Some(preview) = &panel.preview {
            return Some(preview.path.clone());
        }
        let entry = self.files_selected_entry()?;
        (!entry.is_dir).then_some(entry.path)
    }
}
