// SPDX-License-Identifier: GPL-3.0-or-later

//! Folder/file pickers: native dialog adapter with in-app tree fallback.

use crate::app::state::CorvusApp;
use crate::i18n::keys;
use crate::platform::{FileDialog, SystemDialog};

use super::model::FilesMode;

impl CorvusApp {
    /// Requests a folder via the system dialog, falling back to the tree picker.
    pub fn request_folder_picker(&mut self) {
        let dialog = SystemDialog::from_env();
        self.pick_folder_with(&dialog);
    }

    /// Requests a file via the system dialog, falling back to the tree picker.
    pub fn request_file_picker(&mut self) {
        let dialog = SystemDialog::from_env();
        self.pick_file_with(&dialog);
    }

    /// Picks a folder using `dialog`, falling back to the in-app tree picker.
    pub fn pick_folder_with(&mut self, dialog: &dyn FileDialog) {
        match dialog.pick_folder() {
            Ok(Some(path)) => {
                if let Ok(canonical) = crate::app::open_folder(&path, self.language) {
                    self.files = None;
                    self.open_folder_tab(canonical);
                } else {
                    self.notice = Some(self.tr(keys::notice::NOTICE_INVALID_PATH).to_owned());
                }
            }
            Ok(None) => self.open_fallback(FilesMode::PickFolder),
            Err(error) => {
                self.notice = Some(self.trf(keys::files::NOTICE_OPEN_FAILED, &[("error", &error)]));
            }
        }
        self.dirty = true;
    }

    /// Picks a file using `dialog`, falling back to the in-app tree picker.
    pub fn pick_file_with(&mut self, dialog: &dyn FileDialog) {
        match dialog.pick_file() {
            Ok(Some(path)) => {
                self.files = None;
                self.open_file_preview(path);
            }
            Ok(None) => self.open_fallback(FilesMode::PickFile),
            Err(error) => {
                self.notice = Some(self.trf(keys::files::NOTICE_OPEN_FAILED, &[("error", &error)]));
            }
        }
        self.dirty = true;
    }

    fn open_fallback(&mut self, mode: FilesMode) {
        let Some(root) = self.active_cwd() else {
            return;
        };
        self.open_files_panel_root(&root, mode);
    }
}
