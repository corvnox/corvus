// SPDX-License-Identifier: GPL-3.0-or-later

//! OS file/path drops routed to sidebar, workspace bar, panes or new tabs.

use std::path::{Path, PathBuf};

use crate::app::modal::{ConfirmAction, confirm_modal};
use crate::app::state::CorvusApp;
use crate::i18n::keys;

impl CorvusApp {
    /// Handles a path dropped from the OS at pointer position `pointer`.
    pub fn drop_external_path(&mut self, path: PathBuf, pointer: (f64, f64)) {
        let xi = pointer.0 as i32;
        let yi = pointer.1 as i32;
        let regions = self.regions(self.size.0, self.size.1);
        if self.sidebar.visible && regions.sidebar.contains(xi, yi) {
            match crate::app::open_folder(&path, self.language) {
                Ok(canonical) => {
                    let added = self.sidebar.add_favorite(&canonical);
                    let key = if added {
                        keys::notice::NOTICE_FAVORITE_ADDED
                    } else {
                        keys::notice::NOTICE_FAVORITE_EXISTS
                    };
                    self.notice = Some(self.tr(key).to_owned());
                    self.persist();
                }
                Err(message) => self.notice = Some(message),
            }
            self.dirty = true;
            return;
        }
        if let Some(hit) = self
            .hit
            .workspaces
            .iter()
            .find(|hit| hit.rect.contains(xi, yi))
        {
            let workspace = hit.workspace;
            if self.open_folder_in_workspace(workspace, &path) {
                self.notice = Some(self.tr(keys::notice::NOTICE_WORKSPACE_OPENED).to_owned());
            }
        } else if let Some((_, pane)) = self
            .hit
            .panes
            .iter()
            .find(|(rect, _)| rect.contains(xi, yi))
        {
            let pane = *pane;
            match quote_path(&path) {
                Some(text) => {
                    self.modal = Some(confirm_modal(
                        self.language,
                        self.tr(keys::modal::MODAL_PASTE_PATH_TITLE),
                        self.tr(keys::modal::MODAL_PASTE_PATH_BODY),
                        Some(text.clone()),
                        ConfirmAction::PastePath { pane, text },
                    ));
                }
                None => self.notice = Some(self.tr(keys::notice::NOTICE_INVALID_PATH).to_owned()),
            }
        } else {
            match crate::app::open_folder(&path, self.language) {
                Ok(canonical) => self.open_folder_tab(canonical),
                Err(message) => self.notice = Some(message),
            }
        }
        self.dirty = true;
    }
}

pub(crate) fn quote_path(path: &Path) -> Option<String> {
    let raw = path.to_str()?;
    if raw.is_empty() || raw.len() > 4096 || raw.chars().any(char::is_control) {
        return None;
    }
    Some(format!("'{}'", raw.replace('\'', "'\\''")))
}
