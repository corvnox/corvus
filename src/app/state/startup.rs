// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke workspace setup and local folder path validation.

use std::path::PathBuf;

use crate::app::drag::{ChromeDragState, DragSource, DropTarget, DropZone};
use crate::i18n::{Language, format, keys, text};
use crate::model::pane::PaneSpec;
use crate::model::split::Axis;

use super::super::state::CorvusApp;

impl CorvusApp {
    pub(super) fn setup_smoke(&mut self) {
        let temp = std::env::temp_dir();
        let _ = self.sidebar.add_favorite(&temp);
        self.sidebar.add_recent(&temp);
        let mut spec = PaneSpec::local(Some(temp.clone()));
        spec.program = Some(String::from("/bin/sh"));
        let first = self.workspace.add_space("Workspace 1", None);
        let mut smoke_target = None;
        if let Some((tab, pane)) = self.workspace.add_tab(spec.clone(), "Corvus", None) {
            smoke_target = Some((tab, pane));
            self.spawn_runtime(pane, &spec);
            let _ = self.workspace.split_pane(
                tab,
                pane,
                Axis::Columns,
                spec.clone(),
                self.config.layout.max_panes,
            );
            let panes = self
                .workspace
                .tab(tab)
                .map(|tab| tab.panes())
                .unwrap_or_default();
            for pane in panes {
                if !self.runtimes.contains_key(&pane) {
                    self.spawn_runtime(pane, &spec);
                }
            }
            if let Some((_, second_pane)) = self.workspace.add_tab(spec.clone(), "Shell", None) {
                self.spawn_runtime(second_pane, &spec);
            }
            let _ = self.workspace.focus_tab(tab);
        }
        let _ = self
            .workspace
            .add_space("Workspace 2", Some(String::from("#7aa2f7")));
        if let Some((_, pane)) = self.workspace.add_tab(spec.clone(), "Edge", None) {
            self.spawn_runtime(pane, &spec);
        }
        if let Some(id) = first {
            self.workspace.focus_space(id);
        }
        if let Some((tab, pane)) = smoke_target {
            self.chrome_drag = Some(ChromeDragState {
                source: DragSource::Folder(temp),
                start: (0, 0),
                active: true,
                target: Some(DropTarget::Pane {
                    tab,
                    pane,
                    zone: DropZone::Right,
                }),
            });
        }
        self.dirty = true;
    }
}

/// Canonicalizes and validates a local folder path with localized errors.
pub fn open_folder(path: &std::path::Path, lang: Language) -> Result<PathBuf, String> {
    let raw = path
        .to_str()
        .ok_or_else(|| text(lang, keys::messages::ERROR_PATH_NON_UTF8).to_owned())?;
    if raw.is_empty() || raw.len() > 4096 || raw.chars().any(char::is_control) {
        return Err(text(lang, keys::notice::NOTICE_INVALID_PATH).to_owned());
    }
    let canonical = std::fs::canonicalize(path).map_err(|_| {
        format(
            lang,
            keys::messages::ERROR_FOLDER_NOT_FOUND,
            &[("path", raw)],
        )
    })?;
    let metadata = std::fs::metadata(&canonical)
        .map_err(|_| text(lang, keys::messages::ERROR_FOLDER_UNREADABLE).to_owned())?;
    if !metadata.is_dir() {
        return Err(text(lang, keys::messages::ERROR_NOT_FOLDER).to_owned());
    }
    Ok(canonical)
}
