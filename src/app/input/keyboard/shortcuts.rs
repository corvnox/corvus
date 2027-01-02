// SPDX-License-Identifier: GPL-3.0-or-later

//! Configurable shortcut chord mapping and active pane lookups.

use winit::keyboard::{Key, ModifiersState};

use crate::app::state::CorvusApp;
use crate::config::shortcuts::matches;
use crate::model::ids::PaneId;
use crate::model::palette::CommandAction;
use crate::model::pane::PaneStatus;

/// Maps a key chord to a palette command using configured shortcuts.
#[must_use]
pub fn shortcut_action(
    app: &CorvusApp,
    logical: &Key,
    mods: ModifiersState,
) -> Option<CommandAction> {
    let cfg = &app.config.shortcuts;
    let table = [
        (&cfg.new_workspace, CommandAction::NewWorkspace),
        (&cfg.close_workspace, CommandAction::CloseWorkspace),
        (&cfg.next_workspace, CommandAction::NextWorkspace),
        (&cfg.prev_workspace, CommandAction::PreviousWorkspace),
        (&cfg.new_tab, CommandAction::NewTab),
        (&cfg.close_tab, CommandAction::CloseTab),
        (&cfg.next_tab, CommandAction::NextTab),
        (&cfg.prev_tab, CommandAction::PreviousTab),
        (&cfg.split_right, CommandAction::SplitColumns),
        (&cfg.split_down, CommandAction::SplitRows),
        (&cfg.close_pane, CommandAction::ClosePane),
        (&cfg.next_pane, CommandAction::NextPane),
        (&cfg.prev_pane, CommandAction::PreviousPane),
        (&cfg.toggle_sidebar, CommandAction::ToggleSidebar),
        (&cfg.themes, CommandAction::OpenThemes),
        (&cfg.palette, CommandAction::OpenPalette),
        (&cfg.zoom, CommandAction::ToggleZoom),
        (&cfg.paste_clipboard, CommandAction::PasteClipboard),
        (&cfg.copy_selection, CommandAction::CopySelection),
        (&cfg.copy_mode, CommandAction::ToggleCopyMode),
        (&cfg.search, CommandAction::SearchScrollback),
        (&cfg.quick_open, CommandAction::OpenQuickOpen),
        (&cfg.files, CommandAction::OpenFilesPanel),
        (&cfg.launcher, CommandAction::OpenLauncher),
        (&cfg.settings, CommandAction::OpenSettings),
        (&cfg.keymap, CommandAction::OpenKeymap),
        (&cfg.welcome, CommandAction::OpenWelcome),
        (&cfg.fullscreen, CommandAction::ToggleFullscreen),
        (&cfg.zen, CommandAction::ToggleZen),
        (&cfg.quit, CommandAction::Quit),
    ];
    table
        .into_iter()
        .find(|(chord, _)| matches(chord, logical, mods) == Some(true))
        .map(|(_, action)| action)
}

pub(super) fn active_pane(app: &CorvusApp) -> Option<PaneId> {
    app.workspace.active().map(|tab| tab.active_pane)
}

pub(super) fn pending_ssh_pane(app: &CorvusApp) -> Option<String> {
    let pane = active_pane(app)?;
    let runtime = app.runtimes.get(&pane)?;
    if runtime.status != PaneStatus::Pending {
        return None;
    }
    app.workspace.spec(pane)?.ssh_profile.clone()
}
