// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening the workspace files panel, previews and cached index.

use std::path::{Path, PathBuf};

use crate::app::state::CorvusApp;
use crate::files::{FileLimits, FileTree, build_index};

use super::model::{FilesMode, FilesPanelState};

impl CorvusApp {
    /// Converts configured file bounds into loader limits.
    #[must_use]
    pub fn file_limits(&self) -> FileLimits {
        let files = &self.config.files;
        FileLimits {
            show_hidden: files.show_hidden,
            max_depth: files.max_depth as usize,
            max_entries: files.max_entries as usize,
            preview_max_bytes: files.preview_max_bytes as usize,
            preview_max_lines: files.preview_max_lines as usize,
        }
    }

    /// Opens the files panel on the active workspace folder.
    pub fn open_files_panel(&mut self) {
        let Some(root) = self.active_cwd() else {
            return;
        };
        self.open_files_panel_root(&root, FilesMode::Browse);
    }

    /// Opens the files panel on an explicit root and mode.
    pub fn open_files_panel_root(&mut self, root: &Path, mode: FilesMode) {
        let limits = self.file_limits();
        let canonical = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        match FileTree::open(&canonical, limits) {
            Ok(tree) => {
                self.files = Some(FilesPanelState {
                    tree,
                    mode,
                    filter: String::new(),
                    selected: 0,
                    preview: None,
                    scroll: 0,
                });
                self.palette = None;
                self.modal = None;
                self.context = None;
                self.welcome = None;
                self.layouts_panel = None;
                self.detached = None;
                self.file_index = build_index(&canonical, &limits).ok();
                self.begin_overlay_motion();
                self.dirty = true;
            }
            Err(error) => {
                self.notice = Some(self.trf(
                    crate::i18n::keys::files::NOTICE_OPEN_FAILED,
                    &[("error", &error)],
                ));
            }
        }
    }

    /// Opens the file panel showing `path` in preview (native picker route).
    pub fn open_file_preview(&mut self, path: PathBuf) {
        let root = path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| path.clone());
        self.open_files_panel_root(&root, FilesMode::Browse);
        self.files_load_preview(&path);
    }

    /// Refreshes the bounded workspace index for quick-open files.
    pub fn refresh_workspace_index(&mut self) {
        let Some(root) = self.active_cwd() else {
            return;
        };
        let canonical = std::fs::canonicalize(&root).unwrap_or(root);
        if self
            .file_index
            .as_ref()
            .is_some_and(|index| index.root == canonical)
        {
            return;
        }
        let limits = self.file_limits();
        self.file_index = build_index(&canonical, &limits).ok();
    }
}
