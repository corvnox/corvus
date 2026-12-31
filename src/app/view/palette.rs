// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the localized command palette paint view.

use crate::i18n::{Language, keys, text};
use crate::model::palette::CommandAction;
use crate::ui::model::{PaletteItem, PaletteView};

use super::super::state::CorvusApp;

pub(super) fn palette_view(app: &CorvusApp) -> Option<PaletteView> {
    let state = app.palette.as_ref()?;
    let matches = state.matches(app.language);
    let items = matches
        .iter()
        .map(|command| PaletteItem {
            title: command.title.to_owned(),
            description: group_label(command.action, app.language).to_owned(),
            shortcut: configured_shortcut(app, command.action, command.shortcut),
        })
        .collect();
    Some(PaletteView {
        query: state.query.clone(),
        items,
        selected: state.selected.min(matches.len().saturating_sub(1)),
    })
}

fn group_label(action: CommandAction, _lang: Language) -> &'static str {
    let key = match action {
        CommandAction::NewWorkspace
        | CommandAction::CloseWorkspace
        | CommandAction::NextWorkspace
        | CommandAction::PreviousWorkspace => keys::chrome::PALETTE_CMD_NEW_WORKSPACE,
        CommandAction::NewTab
        | CommandAction::CloseTab
        | CommandAction::NextTab
        | CommandAction::PreviousTab
        | CommandAction::ManageSsh => keys::chrome::PALETTE_CMD_NEW_TAB,
        CommandAction::SplitColumns
        | CommandAction::SplitRows
        | CommandAction::ClosePane
        | CommandAction::NextPane
        | CommandAction::PreviousPane
        | CommandAction::ToggleZoom => keys::chrome::PALETTE_CMD_SPLIT_RIGHT,
        _ => keys::chrome::PALETTE_CMD_PALETTE,
    };
    text(_lang, key)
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
        CommandAction::Quit => &cfg.quit,
        _ => return fallback.to_owned(),
    };
    chord.clone()
}
