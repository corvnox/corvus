// SPDX-License-Identifier: GPL-3.0-or-later

//! Static command palette catalog entries.

use super::action::CommandAction;
use super::catalog::Command;

pub(super) const CATALOG: [Command; 15] = [
    Command {
        action: CommandAction::NewTab,
        title: "New Tab",
        shortcut: "Ctrl+Shift+T",
    },
    Command {
        action: CommandAction::SplitColumns,
        title: "Split Right",
        shortcut: "Ctrl+Shift+D",
    },
    Command {
        action: CommandAction::SplitRows,
        title: "Split Down",
        shortcut: "Ctrl+Shift+E",
    },
    Command {
        action: CommandAction::ClosePane,
        title: "Close Pane",
        shortcut: "Ctrl+Shift+X",
    },
    Command {
        action: CommandAction::CloseTab,
        title: "Close Tab",
        shortcut: "Ctrl+Shift+W",
    },
    Command {
        action: CommandAction::NextTab,
        title: "Next Tab",
        shortcut: "Ctrl+Tab",
    },
    Command {
        action: CommandAction::PreviousTab,
        title: "Previous Tab",
        shortcut: "Ctrl+Shift+Tab",
    },
    Command {
        action: CommandAction::ToggleSidebar,
        title: "Toggle Sidebar",
        shortcut: "Ctrl+Shift+B",
    },
    Command {
        action: CommandAction::ManageSsh,
        title: "Manage SSH",
        shortcut: "",
    },
    Command {
        action: CommandAction::OpenThemes,
        title: "Theme Panel",
        shortcut: "Ctrl+Shift+R",
    },
    Command {
        action: CommandAction::ToggleZoom,
        title: "Toggle Pane Zoom",
        shortcut: "F6",
    },
    Command {
        action: CommandAction::NextPane,
        title: "Focus Next Pane",
        shortcut: "Ctrl+Shift+]",
    },
    Command {
        action: CommandAction::PreviousPane,
        title: "Focus Previous Pane",
        shortcut: "Ctrl+Shift+[",
    },
    Command {
        action: CommandAction::ExportScrollback,
        title: "Export Scrollback",
        shortcut: "",
    },
    Command {
        action: CommandAction::Quit,
        title: "Quit Corvus",
        shortcut: "Ctrl+Shift+Q",
    },
];
