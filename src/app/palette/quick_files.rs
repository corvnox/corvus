// SPDX-License-Identifier: GPL-3.0-or-later

//! Quick-open entries for files/folders of the active workspace root.

use crate::app::state::CorvusApp;
use crate::i18n::{keys, text};
use crate::model::palette::PaletteAction;

use super::entries::PaletteEntry;

pub(super) fn workspace_files(app: &CorvusApp) -> Vec<PaletteEntry> {
    let Some(index) = app.file_index.as_ref() else {
        return Vec::new();
    };
    let active_root = app
        .active_cwd()
        .and_then(|path| std::fs::canonicalize(path).ok());
    if active_root.as_deref() != Some(index.root.as_path()) {
        return Vec::new();
    }
    let section = text(app.language, keys::palette::PALETTE_SECTION_FILES);
    index
        .entries
        .iter()
        .map(|entry| {
            let relative = entry.path.strip_prefix(&index.root).unwrap_or(&entry.path);
            let action = if entry.is_dir {
                PaletteAction::BrowseFolder(entry.path.clone())
            } else {
                PaletteAction::OpenFile(entry.path.clone())
            };
            PaletteEntry {
                id: format!("file:{}", entry.path.display()),
                title: relative.display().to_string(),
                description: section.to_owned(),
                shortcut: String::new(),
                action,
                enabled: true,
                highlight: Vec::new(),
            }
        })
        .collect()
}
