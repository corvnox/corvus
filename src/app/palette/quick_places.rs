// SPDX-License-Identifier: GPL-3.0-or-later

//! Quick-open entries for local profiles, folders and saved layouts.

use crate::app::state::CorvusApp;
use crate::i18n::{keys, text};
use crate::model::palette::PaletteAction;

use super::entries::PaletteEntry;
use super::quick_sections::entry;

pub(super) fn profiles(app: &CorvusApp) -> Vec<PaletteEntry> {
    let section = text(app.language, keys::palette::PALETTE_SECTION_PROFILES);
    app.profiles
        .iter()
        .enumerate()
        .map(|(index, profile)| {
            entry(
                format!("profile:{}", profile.name),
                profile.name.clone(),
                section.to_owned(),
                PaletteAction::OpenProfile(index),
            )
        })
        .collect()
}

pub(super) fn folders(app: &CorvusApp) -> Vec<PaletteEntry> {
    let section = text(app.language, keys::palette::PALETTE_SECTION_FOLDERS);
    let mut seen: Vec<&std::path::PathBuf> = Vec::new();
    let mut items = Vec::new();
    for path in app
        .sidebar
        .favorites
        .iter()
        .chain(app.sidebar.recent.iter())
    {
        if seen.contains(&path) {
            continue;
        }
        seen.push(path);
        let title = path
            .file_name()
            .and_then(|name| name.to_str())
            .map(str::to_owned)
            .unwrap_or_else(|| path.display().to_string());
        items.push(entry(
            format!("folder:{}", path.display()),
            title,
            format!("{section} · {}", path.display()),
            PaletteAction::OpenFolder(path.clone()),
        ));
    }
    items
}

pub(super) fn layouts(app: &CorvusApp) -> Vec<PaletteEntry> {
    let section = text(app.language, keys::palette::PALETTE_SECTION_LAYOUTS);
    let mut items = Vec::new();
    for layout in app.layouts.iter().rev() {
        let Some(raw) = layout.workspace else {
            continue;
        };
        let workspace = crate::model::ids::WorkspaceId::new(raw);
        let Some(space) = app.workspace.space(workspace) else {
            continue;
        };
        items.push(entry(
            format!("layout:{raw}:{}", layout.name),
            layout.name.clone(),
            format!("{section} · {}", space.title),
            PaletteAction::RestoreLayout {
                workspace,
                name: layout.name.clone(),
            },
        ));
    }
    items
}
