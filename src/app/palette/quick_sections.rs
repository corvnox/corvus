// SPDX-License-Identifier: GPL-3.0-or-later

//! Quick-open entry builders for workspaces, tabs, SSH, profiles, folders and layouts.

use crate::app::state::CorvusApp;
use crate::i18n::{keys, text};
use crate::model::palette::PaletteAction;

use super::entries::PaletteEntry;

pub(super) fn entry(
    id: String,
    title: String,
    description: String,
    action: PaletteAction,
) -> PaletteEntry {
    PaletteEntry {
        id,
        title,
        description,
        shortcut: String::new(),
        action,
        enabled: true,
        highlight: Vec::new(),
    }
}

pub(super) fn workspaces(app: &CorvusApp) -> Vec<PaletteEntry> {
    let section = text(app.language, keys::palette::PALETTE_SECTION_WORKSPACE);
    app.workspace
        .spaces
        .iter()
        .map(|space| {
            entry(
                format!("ws:{}", space.id.get()),
                space.title.clone(),
                section.to_owned(),
                PaletteAction::FocusWorkspace(space.id),
            )
        })
        .collect()
}

pub(super) fn tabs(app: &CorvusApp) -> Vec<PaletteEntry> {
    let section = text(app.language, keys::palette::PALETTE_SECTION_TABS);
    let mut items = Vec::new();
    for space in &app.workspace.spaces {
        for tab in &space.tabs {
            items.push(entry(
                format!("tab:{}", tab.id.get()),
                tab.title.clone(),
                format!("{section} · {}", space.title),
                PaletteAction::FocusTab(tab.id),
            ));
        }
    }
    items
}

pub(super) fn ssh_profiles(app: &CorvusApp) -> Vec<PaletteEntry> {
    let section = text(app.language, keys::palette::PALETTE_SECTION_SSH);
    app.ssh
        .profiles
        .iter()
        .map(|profile| {
            entry(
                format!("ssh:{}", profile.name),
                profile.name.clone(),
                section.to_owned(),
                PaletteAction::OpenSsh(profile.name.clone()),
            )
        })
        .collect()
}
