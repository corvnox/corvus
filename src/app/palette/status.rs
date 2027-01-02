// SPDX-License-Identifier: GPL-3.0-or-later

//! Contextual enabled/disabled state for palette commands.

use crate::app::state::CorvusApp;
use crate::i18n::keys;
use crate::model::palette::CommandAction;

/// Returns a localized disabled-reason key when `action` cannot run now.
#[must_use]
pub fn command_disabled_reason(app: &CorvusApp, action: CommandAction) -> Option<&'static str> {
    let active = app.workspace.active();
    let pane_count = active.map(|tab| tab.panes().len()).unwrap_or(0);
    let spaces = app.workspace.spaces.len();
    let tabs = app
        .workspace
        .active_space
        .and_then(|id| app.workspace.space(id))
        .map(|space| space.tabs.len())
        .unwrap_or(0);
    let active_pane = active.map(|tab| tab.active_pane);
    let live =
        active_pane.is_some_and(|pane| app.runtimes.get(&pane).is_some_and(|rt| rt.is_live()));
    let has_selection = active_pane.is_some_and(|pane| {
        app.text
            .panes
            .get(&pane)
            .is_some_and(|state| state.selection.normalized().is_some())
    });
    match action {
        CommandAction::CloseWorkspace => {
            (spaces == 0).then_some(keys::palette::PALETTE_REASON_NOTHING_TO_CLOSE)
        }
        CommandAction::NextWorkspace | CommandAction::PreviousWorkspace => {
            (spaces <= 1).then_some(keys::palette::PALETTE_REASON_SINGLE_ITEM)
        }
        CommandAction::CloseTab => {
            (tabs == 0).then_some(keys::palette::PALETTE_REASON_NOTHING_TO_CLOSE)
        }
        CommandAction::NextTab | CommandAction::PreviousTab => {
            (tabs <= 1).then_some(keys::palette::PALETTE_REASON_SINGLE_ITEM)
        }
        CommandAction::SplitColumns | CommandAction::SplitRows => (active_pane.is_none()
            || pane_count >= app.config.layout.max_panes)
            .then_some(keys::palette::PALETTE_REASON_PANE_LIMIT),
        CommandAction::NextPane | CommandAction::PreviousPane => {
            (pane_count <= 1).then_some(keys::palette::PALETTE_REASON_SINGLE_ITEM)
        }
        CommandAction::ToggleZoom | CommandAction::ClosePane => active_pane
            .is_none()
            .then_some(keys::palette::PALETTE_REASON_NOTHING_TO_CLOSE),
        CommandAction::SearchScrollback
        | CommandAction::ToggleCopyMode
        | CommandAction::PasteClipboard
        | CommandAction::ExportScrollback => {
            (!live).then_some(keys::palette::PALETTE_REASON_NO_SESSION)
        }
        CommandAction::CopySelection => {
            if !live {
                Some(keys::palette::PALETTE_REASON_NO_SESSION)
            } else if !has_selection {
                Some(keys::palette::PALETTE_REASON_NO_SELECTION)
            } else {
                None
            }
        }
        _ => None,
    }
}
