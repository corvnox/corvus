// SPDX-License-Identifier: GPL-3.0-or-later

//! Building palette entries from the static command catalog.

use crate::app::state::CorvusApp;
use crate::i18n::{keys, text};
use crate::model::palette::{CommandAction, PaletteAction, catalog_for};

use super::entries::PaletteEntry;
use super::status::command_disabled_reason;

pub(super) fn command_entries(app: &CorvusApp) -> Vec<PaletteEntry> {
    catalog_for(app.language)
        .into_iter()
        .map(|command| {
            let section = text(app.language, section_key(command.action));
            let disabled = command_disabled_reason(app, command.action);
            let description = match disabled {
                Some(reason) => format!("{section} · {}", text(app.language, reason)),
                None => section.to_owned(),
            };
            PaletteEntry {
                id: format!("cmd:{:?}", command.action),
                title: command.title.to_owned(),
                description,
                shortcut: configured_shortcut(app, command.action, command.shortcut),
                action: PaletteAction::Command(command.action),
                enabled: disabled.is_none(),
                highlight: Vec::new(),
            }
        })
        .collect()
}

pub(super) fn section_key(action: CommandAction) -> &'static str {
    match action {
        CommandAction::NewWorkspace
        | CommandAction::CloseWorkspace
        | CommandAction::NextWorkspace
        | CommandAction::PreviousWorkspace => keys::palette::PALETTE_SECTION_WORKSPACE,
        CommandAction::NewTab
        | CommandAction::CloseTab
        | CommandAction::NextTab
        | CommandAction::PreviousTab
        | CommandAction::SearchScrollback
        | CommandAction::CopySelection
        | CommandAction::ToggleCopyMode
        | CommandAction::PasteClipboard
        | CommandAction::ExportScrollback => keys::palette::PALETTE_SECTION_TERMINAL,
        CommandAction::SplitColumns
        | CommandAction::SplitRows
        | CommandAction::ClosePane
        | CommandAction::NextPane
        | CommandAction::PreviousPane
        | CommandAction::ToggleZoom => keys::palette::PALETTE_SECTION_PANE,
        CommandAction::ToggleSidebar | CommandAction::OpenThemes => {
            keys::palette::PALETTE_SECTION_VIEW
        }
        CommandAction::ManageSsh => keys::palette::PALETTE_SECTION_SSH,
        _ => keys::palette::PALETTE_SECTION_TOOLS,
    }
}

fn configured_shortcut(app: &CorvusApp, action: CommandAction, fallback: &str) -> String {
    let cfg = &app.config.shortcuts;
    let chord = match action {
        CommandAction::NewWorkspace => &cfg.new_workspace,
        CommandAction::CloseWorkspace => &cfg.close_workspace,
        CommandAction::NextWorkspace => &cfg.next_workspace,
        CommandAction::PreviousWorkspace => &cfg.prev_workspace,
        CommandAction::NewTab => &cfg.new_tab,
        CommandAction::CloseTab => &cfg.close_tab,
        CommandAction::NextTab => &cfg.next_tab,
        CommandAction::PreviousTab => &cfg.prev_tab,
        CommandAction::SplitColumns => &cfg.split_right,
        CommandAction::SplitRows => &cfg.split_down,
        CommandAction::ClosePane => &cfg.close_pane,
        CommandAction::NextPane => &cfg.next_pane,
        CommandAction::PreviousPane => &cfg.prev_pane,
        CommandAction::ToggleSidebar => &cfg.toggle_sidebar,
        CommandAction::OpenThemes => &cfg.themes,
        CommandAction::OpenPalette => &cfg.palette,
        CommandAction::ToggleZoom => &cfg.zoom,
        CommandAction::PasteClipboard => &cfg.paste_clipboard,
        CommandAction::CopySelection => &cfg.copy_selection,
        CommandAction::ToggleCopyMode => &cfg.copy_mode,
        CommandAction::SearchScrollback => &cfg.search,
        CommandAction::OpenQuickOpen => &cfg.quick_open,
        CommandAction::OpenFilesPanel => &cfg.files,
        CommandAction::OpenLauncher => &cfg.launcher,
        CommandAction::OpenSettings => &cfg.settings,
        CommandAction::OpenKeymap => &cfg.keymap,
        CommandAction::OpenWelcome => &cfg.welcome,
        CommandAction::ToggleFullscreen => &cfg.fullscreen,
        CommandAction::ToggleZen => &cfg.zen,
        CommandAction::Quit => &cfg.quit,
        _ => return fallback.to_owned(),
    };
    chord.clone()
}
