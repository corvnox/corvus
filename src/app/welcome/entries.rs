// SPDX-License-Identifier: GPL-3.0-or-later

//! Quick actions, recent folders and shortcut cheatsheet for welcome.

use crate::app::settings::shortcut_label;
use crate::app::state::CorvusApp;
use crate::i18n::{keys, text};
use crate::model::palette::{CommandAction, PaletteAction};

/// One welcome action/recent row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WelcomeEntry {
    /// Localized row title.
    pub title: String,
    /// Localized detail, path or shortcut.
    pub detail: String,
    /// Action dispatched on selection.
    pub action: PaletteAction,
}

pub fn entries(app: &CorvusApp) -> Vec<WelcomeEntry> {
    let lang = app.language;
    let mut items = Vec::new();
    let mut push = |title: &str, detail: String, action: PaletteAction| {
        items.push(WelcomeEntry {
            title: title.to_owned(),
            detail,
            action,
        });
    };
    push(
        text(lang, keys::chrome::PALETTE_CMD_NEW_TAB),
        app.config.shortcuts.new_tab.clone(),
        PaletteAction::Command(CommandAction::NewTab),
    );
    push(
        text(lang, keys::chrome::PALETTE_CMD_OPEN_FOLDER),
        String::new(),
        PaletteAction::PickFolder,
    );
    push(
        text(lang, keys::chrome::PALETTE_CMD_OPEN_FILE),
        String::new(),
        PaletteAction::PickFile,
    );
    push(
        text(lang, keys::chrome::PALETTE_CMD_SSH),
        String::new(),
        PaletteAction::Command(CommandAction::ManageSsh),
    );
    push(
        text(lang, keys::chrome::PALETTE_CMD_PALETTE),
        app.config.shortcuts.palette.clone(),
        PaletteAction::Command(CommandAction::OpenPalette),
    );
    push(
        text(lang, keys::chrome::PALETTE_CMD_SETTINGS),
        app.config.shortcuts.settings.clone(),
        PaletteAction::Command(CommandAction::OpenSettings),
    );
    push(
        text(lang, keys::chrome::PALETTE_CMD_FILES),
        app.config.shortcuts.files.clone(),
        PaletteAction::Command(CommandAction::OpenFilesPanel),
    );
    push(
        text(lang, keys::chrome::PALETTE_CMD_LAYOUTS),
        String::new(),
        PaletteAction::Command(CommandAction::ManageLayouts),
    );
    super::entries_recent::push_recents(app, &mut items);
    items
}

/// Shortcut cheatsheet rows (label, chord) for welcome.
#[must_use]
pub fn cheatsheet(app: &CorvusApp) -> Vec<(String, String)> {
    let indices = [0usize, 4, 15, 21, 22, 23, 24, 26];
    indices
        .into_iter()
        .filter_map(|index| {
            let chord = app.config.shortcuts.entry(index)?;
            if chord.is_empty() {
                return None;
            }
            Some((
                shortcut_label(app.language, index).to_owned(),
                chord.to_owned(),
            ))
        })
        .collect()
}
