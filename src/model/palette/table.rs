// SPDX-License-Identifier: GPL-3.0-or-later

//! Static command palette catalog entries.

use super::action::CommandAction;
use super::catalog::Command;

const fn cmd(action: CommandAction, title: &'static str, shortcut: &'static str) -> Command {
    Command {
        action,
        title,
        shortcut,
    }
}

pub(super) const CATALOG: [Command; 20] = [
    cmd(CommandAction::NewWorkspace, "New Workspace", "Ctrl+Shift+N"),
    cmd(CommandAction::CloseWorkspace, "Close Workspace", ""),
    cmd(
        CommandAction::NextWorkspace,
        "Next Workspace",
        "Ctrl+Alt+Tab",
    ),
    cmd(
        CommandAction::PreviousWorkspace,
        "Previous Workspace",
        "Ctrl+Alt+Shift+Tab",
    ),
    cmd(CommandAction::NewTab, "New Terminal", "Ctrl+Shift+T"),
    cmd(CommandAction::SplitColumns, "Split Right", "Ctrl+Shift+D"),
    cmd(CommandAction::SplitRows, "Split Down", "Ctrl+Shift+E"),
    cmd(CommandAction::ClosePane, "Close Pane", "Ctrl+Shift+X"),
    cmd(CommandAction::CloseTab, "Close Terminal", "Ctrl+Shift+W"),
    cmd(CommandAction::NextTab, "Next Terminal", "Ctrl+Tab"),
    cmd(
        CommandAction::PreviousTab,
        "Previous Terminal",
        "Ctrl+Shift+Tab",
    ),
    cmd(
        CommandAction::ToggleSidebar,
        "Toggle Sidebar",
        "Ctrl+Shift+B",
    ),
    cmd(CommandAction::ManageSsh, "Manage SSH", ""),
    cmd(
        CommandAction::OpenPalette,
        "Command Palette",
        "Ctrl+Shift+P",
    ),
    cmd(CommandAction::OpenThemes, "Theme Panel", "Ctrl+Shift+R"),
    cmd(CommandAction::ToggleZoom, "Toggle Pane Zoom", "F6"),
    cmd(CommandAction::NextPane, "Focus Next Pane", "Ctrl+Shift+]"),
    cmd(
        CommandAction::PreviousPane,
        "Focus Previous Pane",
        "Ctrl+Shift+[",
    ),
    cmd(CommandAction::ExportScrollback, "Export Scrollback", ""),
    cmd(CommandAction::Quit, "Quit Corvus", "Ctrl+Shift+Q"),
];
