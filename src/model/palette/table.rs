// SPDX-License-Identifier: GPL-3.0-or-later

//! Static command palette catalog entries referencing i18n keys.

use crate::i18n::keys::chrome as k;

use super::action::CommandAction::{self, *};
use super::catalog::Command;

const fn cmd(action: CommandAction, title_key: &'static str, shortcut: &'static str) -> Command {
    Command {
        action,
        title: "",
        title_key,
        shortcut,
    }
}

pub(super) const CATALOG: [Command; 37] = [
    cmd(NewWorkspace, k::PALETTE_CMD_NEW_WORKSPACE, "Ctrl+Shift+N"),
    cmd(CloseWorkspace, k::PALETTE_CMD_CLOSE_WORKSPACE, ""),
    cmd(NextWorkspace, k::PALETTE_CMD_NEXT_WORKSPACE, "Ctrl+Alt+Tab"),
    cmd(
        PreviousWorkspace,
        k::PALETTE_CMD_PREV_WORKSPACE,
        "Ctrl+Alt+Shift+Tab",
    ),
    cmd(NewTab, k::PALETTE_CMD_NEW_TAB, "Ctrl+Shift+T"),
    cmd(SplitColumns, k::PALETTE_CMD_SPLIT_RIGHT, "Ctrl+Shift+D"),
    cmd(SplitRows, k::PALETTE_CMD_SPLIT_DOWN, "Ctrl+Shift+E"),
    cmd(ClosePane, k::PALETTE_CMD_CLOSE_PANE, "Ctrl+Shift+X"),
    cmd(CloseTab, k::PALETTE_CMD_CLOSE_TAB, "Ctrl+Shift+W"),
    cmd(NextTab, k::PALETTE_CMD_NEXT_TAB, "Ctrl+Tab"),
    cmd(PreviousTab, k::PALETTE_CMD_PREV_TAB, "Ctrl+Shift+Tab"),
    cmd(ToggleSidebar, k::PALETTE_CMD_TOGGLE_SIDEBAR, "Ctrl+Shift+B"),
    cmd(ManageSsh, k::PALETTE_CMD_SSH, ""),
    cmd(OpenPalette, k::PALETTE_CMD_PALETTE, "Ctrl+Shift+P"),
    cmd(OpenThemes, k::PALETTE_CMD_THEMES, "Ctrl+Shift+R"),
    cmd(ToggleZoom, k::PALETTE_CMD_ZOOM, "F6"),
    cmd(NextPane, k::PALETTE_CMD_NEXT_PANE, "Ctrl+Shift+]"),
    cmd(PreviousPane, k::PALETTE_CMD_PREV_PANE, "Ctrl+Shift+["),
    cmd(ExportScrollback, k::PALETTE_CMD_EXPORT, ""),
    cmd(PasteClipboard, k::PALETTE_CMD_PASTE, "Ctrl+Shift+V"),
    cmd(CopySelection, k::PALETTE_CMD_COPY_SELECTION, "Ctrl+Shift+C"),
    cmd(ToggleCopyMode, k::PALETTE_CMD_COPY_MODE, "Ctrl+Shift+Space"),
    cmd(SearchScrollback, k::PALETTE_CMD_SEARCH, "Ctrl+Shift+F"),
    cmd(OpenQuickOpen, k::PALETTE_CMD_QUICK_OPEN, "Ctrl+P"),
    cmd(OpenFilesPanel, k::PALETTE_CMD_FILES, "Ctrl+Shift+O"),
    cmd(OpenLauncher, k::PALETTE_CMD_LAUNCHER, "Ctrl+Shift+A"),
    cmd(OpenFolderPicker, k::PALETTE_CMD_OPEN_FOLDER, ""),
    cmd(OpenFilePicker, k::PALETTE_CMD_OPEN_FILE, ""),
    cmd(OpenSettings, k::PALETTE_CMD_SETTINGS, "Ctrl+Shift+,"),
    cmd(OpenKeymap, k::PALETTE_CMD_KEYMAP, ""),
    cmd(OpenWelcome, k::PALETTE_CMD_WELCOME, "F1"),
    cmd(ReopenClosed, k::PALETTE_CMD_REOPEN, ""),
    cmd(ManageLayouts, k::PALETTE_CMD_LAYOUTS, ""),
    cmd(OpenDetachedSessions, k::PALETTE_CMD_DETACHED, ""),
    cmd(ToggleFullscreen, k::PALETTE_CMD_FULLSCREEN, "F11"),
    cmd(ToggleZen, k::PALETTE_CMD_ZEN, "Ctrl+Shift+Z"),
    cmd(Quit, k::PALETTE_CMD_QUIT, "Ctrl+Shift+Q"),
];
