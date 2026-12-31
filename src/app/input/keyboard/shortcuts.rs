// SPDX-License-Identifier: GPL-3.0-or-later

//! Shortcut chord mapping and active/pending pane lookups.

use winit::keyboard::{Key, ModifiersState, NamedKey};

use crate::app::state::CorvusApp;
use crate::model::ids::PaneId;
use crate::model::palette::CommandAction;
use crate::model::pane::PaneStatus;

/// Maps a key chord to a palette command.
#[must_use]
pub fn shortcut_action(logical: &Key, mods: ModifiersState) -> Option<CommandAction> {
    let ctrl = mods.control_key();
    let shift = mods.shift_key();
    let alt = mods.alt_key();
    let sup = mods.super_key();
    if ctrl && shift && !alt && !sup {
        if let Key::Character(chars) = logical {
            let ch = chars.chars().next()?.to_ascii_lowercase();
            return match ch {
                't' => Some(CommandAction::NewTab),
                'w' => Some(CommandAction::CloseTab),
                'd' => Some(CommandAction::SplitColumns),
                'e' => Some(CommandAction::SplitRows),
                'x' => Some(CommandAction::ClosePane),
                'q' => Some(CommandAction::Quit),
                'b' => Some(CommandAction::ToggleSidebar),
                'r' => Some(CommandAction::OpenThemes),
                ']' | '}' => Some(CommandAction::NextPane),
                '[' | '{' => Some(CommandAction::PreviousPane),
                _ => None,
            };
        }
        if matches!(logical, Key::Named(NamedKey::Tab)) {
            return Some(CommandAction::PreviousTab);
        }
    }
    if ctrl && !shift && !alt && !sup && matches!(logical, Key::Named(NamedKey::Tab)) {
        return Some(CommandAction::NextTab);
    }
    None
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
