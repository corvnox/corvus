// SPDX-License-Identifier: GPL-3.0-or-later

//! New-terminal launcher and file-picker entries.

use crate::app::state::CorvusApp;
use crate::i18n::{keys, text};
use crate::model::palette::{CommandAction, PaletteAction};

use super::entries::PaletteEntry;
use super::quick_places::{folders, profiles};
use super::quick_sections::{entry, ssh_profiles};
use super::status::command_disabled_reason;

pub(super) fn launcher_entries(app: &CorvusApp) -> Vec<PaletteEntry> {
    let mut items = Vec::new();
    let section = text(app.language, keys::files::LAUNCHER_SECTION);
    let shell_disabled = command_disabled_reason(app, CommandAction::NewTab).is_some();
    items.push(PaletteEntry {
        id: String::from("launcher:shell"),
        title: text(app.language, keys::files::LAUNCHER_SHELL).to_owned(),
        description: section.to_owned(),
        shortcut: app.config.shortcuts.new_tab.clone(),
        action: PaletteAction::Command(CommandAction::NewTab),
        enabled: !shell_disabled,
        highlight: Vec::new(),
    });
    items.extend(profiles(app));
    items.extend(folders(app));
    items.extend(ssh_profiles(app));
    let tools = text(app.language, keys::palette::PALETTE_SECTION_TOOLS);
    items.push(entry(
        String::from("launcher:open_folder"),
        text(app.language, keys::chrome::PALETTE_CMD_OPEN_FOLDER).to_owned(),
        tools.to_owned(),
        PaletteAction::PickFolder,
    ));
    items.push(entry(
        String::from("launcher:open_file"),
        text(app.language, keys::chrome::PALETTE_CMD_OPEN_FILE).to_owned(),
        tools.to_owned(),
        PaletteAction::PickFile,
    ));
    items
}
