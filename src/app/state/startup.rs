// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke workspace setup and local folder path validation.

use std::path::PathBuf;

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
        if let Some((tab, pane)) = self.workspace.add_tab(spec.clone(), "Corvus", None) {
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
            if let Some((second_tab, second_pane)) =
                self.workspace.add_tab(spec.clone(), "Shell", None)
            {
                let _ = second_tab;
                self.spawn_runtime(second_pane, &spec);
            }
            let _ = self.workspace.focus_tab(tab);
        }
        self.dirty = true;
    }
}

/// Canonicalizes and validates a local folder path.
pub fn open_folder(path: &std::path::Path) -> Result<PathBuf, String> {
    let raw = path.to_str().ok_or_else(|| String::from("ruta no UTF-8"))?;
    if raw.is_empty() || raw.len() > 4096 || raw.chars().any(char::is_control) {
        return Err(String::from("ruta invalida"));
    }
    let canonical =
        std::fs::canonicalize(path).map_err(|_| format!("carpeta no encontrada: {raw}"))?;
    let metadata =
        std::fs::metadata(&canonical).map_err(|_| String::from("carpeta inaccesible"))?;
    if !metadata.is_dir() {
        return Err(String::from("la ruta no es una carpeta"));
    }
    Ok(canonical)
}
