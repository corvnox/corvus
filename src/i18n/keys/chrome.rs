// SPDX-License-Identifier: GPL-3.0-or-later

//! Status bar, bars, tabs and palette command translation keys.

pub const STATUS_NO_WORKSPACE: &str = "status.no_workspace";
pub const STATUS_NO_TERMINAL: &str = "status.no_terminal";
pub const STATUS_SUMMARY: &str = "status.summary";
pub const STATUS_SSH_FALLBACK: &str = "status.ssh_fallback";
pub const STATUS_ZOOM: &str = "status.zoom";
pub const BAR_SSH: &str = "bar.ssh";
pub const BAR_SIDEBAR_TOGGLE: &str = "bar.sidebar_toggle";
pub const BAR_NEW_WORKSPACE: &str = "bar.new_workspace";
pub const BAR_NEW_TAB: &str = "bar.new_tab";
pub const TABS_CLOSE: &str = "tabs.close";
pub const TABS_ATTENTION: &str = "tabs.attention";
pub const TABS_PROGRESS: &str = "tabs.progress";
pub const TABS_PANES: &str = "tabs.panes";
pub const WORKSPACE_CLOSE: &str = "workspace.close";

pub const PALETTE_CMD_NEW_WORKSPACE: &str = "palette.cmd.new_workspace";
pub const PALETTE_CMD_CLOSE_WORKSPACE: &str = "palette.cmd.close_workspace";
pub const PALETTE_CMD_NEXT_WORKSPACE: &str = "palette.cmd.next_workspace";
pub const PALETTE_CMD_PREV_WORKSPACE: &str = "palette.cmd.prev_workspace";
pub const PALETTE_CMD_NEW_TAB: &str = "palette.cmd.new_tab";
pub const PALETTE_CMD_SPLIT_RIGHT: &str = "palette.cmd.split_right";
pub const PALETTE_CMD_SPLIT_DOWN: &str = "palette.cmd.split_down";
pub const PALETTE_CMD_CLOSE_PANE: &str = "palette.cmd.close_pane";
pub const PALETTE_CMD_CLOSE_TAB: &str = "palette.cmd.close_tab";
pub const PALETTE_CMD_NEXT_TAB: &str = "palette.cmd.next_tab";
pub const PALETTE_CMD_PREV_TAB: &str = "palette.cmd.prev_tab";
pub const PALETTE_CMD_TOGGLE_SIDEBAR: &str = "palette.cmd.toggle_sidebar";
pub const PALETTE_CMD_SSH: &str = "palette.cmd.ssh";
pub const PALETTE_CMD_PALETTE: &str = "palette.cmd.palette";
pub const PALETTE_CMD_THEMES: &str = "palette.cmd.themes";
pub const PALETTE_CMD_ZOOM: &str = "palette.cmd.zoom";
pub const PALETTE_CMD_NEXT_PANE: &str = "palette.cmd.next_pane";
pub const PALETTE_CMD_PREV_PANE: &str = "palette.cmd.prev_pane";
pub const PALETTE_CMD_EXPORT: &str = "palette.cmd.export";
pub const PALETTE_CMD_PASTE: &str = "palette.cmd.paste";
pub const PALETTE_CMD_QUIT: &str = "palette.cmd.quit";

/// All keys in this module.
pub const ALL: &[&str] = &[
    STATUS_NO_WORKSPACE,
    STATUS_NO_TERMINAL,
    STATUS_SUMMARY,
    STATUS_SSH_FALLBACK,
    STATUS_ZOOM,
    BAR_SSH,
    BAR_SIDEBAR_TOGGLE,
    BAR_NEW_WORKSPACE,
    BAR_NEW_TAB,
    TABS_CLOSE,
    TABS_ATTENTION,
    TABS_PROGRESS,
    TABS_PANES,
    WORKSPACE_CLOSE,
    PALETTE_CMD_NEW_WORKSPACE,
    PALETTE_CMD_CLOSE_WORKSPACE,
    PALETTE_CMD_NEXT_WORKSPACE,
    PALETTE_CMD_PREV_WORKSPACE,
    PALETTE_CMD_NEW_TAB,
    PALETTE_CMD_SPLIT_RIGHT,
    PALETTE_CMD_SPLIT_DOWN,
    PALETTE_CMD_CLOSE_PANE,
    PALETTE_CMD_CLOSE_TAB,
    PALETTE_CMD_NEXT_TAB,
    PALETTE_CMD_PREV_TAB,
    PALETTE_CMD_TOGGLE_SIDEBAR,
    PALETTE_CMD_SSH,
    PALETTE_CMD_PALETTE,
    PALETTE_CMD_THEMES,
    PALETTE_CMD_ZOOM,
    PALETTE_CMD_NEXT_PANE,
    PALETTE_CMD_PREV_PANE,
    PALETTE_CMD_EXPORT,
    PALETTE_CMD_PASTE,
    PALETTE_CMD_QUIT,
];
