// SPDX-License-Identifier: GPL-3.0-or-later

//! OS file/path drops routed to sidebar, workspace bar, panes or new tabs.

use std::path::{Path, PathBuf};

use crate::app::modal::{ConfirmAction, confirm_modal};
use crate::app::state::CorvusApp;

impl CorvusApp {
    /// Handles a path dropped from the OS at pointer position `pointer`.
    pub fn drop_external_path(&mut self, path: PathBuf, pointer: (f64, f64)) {
        let xi = pointer.0 as i32;
        let yi = pointer.1 as i32;
        let (width, height) = self.size;
        let regions = self.regions(width, height);
        if self.sidebar.visible && regions.sidebar.contains(xi, yi) {
            match crate::app::open_folder(&path) {
                Ok(canonical) => {
                    let added = self.sidebar.add_favorite(&canonical);
                    self.notice = Some(String::from(if added {
                        "carpeta añadida a favoritos"
                    } else {
                        "la carpeta ya estaba en favoritos"
                    }));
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
                self.notice = Some(String::from("carpeta abierta en el workspace"));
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
                        "Pegar ruta",
                        "Se pegara la ruta citada en la terminal activa.",
                        Some(text.clone()),
                        ConfirmAction::PastePath { pane, text },
                    ));
                }
                None => self.notice = Some(String::from("ruta invalida")),
            }
        } else {
            match crate::app::open_folder(&path) {
                Ok(canonical) => self.open_folder_tab(canonical),
                Err(message) => self.notice = Some(message),
            }
        }
        self.dirty = true;
    }
}

fn quote_path(path: &Path) -> Option<String> {
    let raw = path.to_str()?;
    if raw.is_empty() || raw.len() > 4096 || raw.chars().any(char::is_control) {
        return None;
    }
    Some(format!("'{}'", raw.replace('\'', "'\\''")))
}
