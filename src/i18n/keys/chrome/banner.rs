// SPDX-License-Identifier: GPL-3.0-or-later

//! Status bar, bars and tab banner keys.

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

/// All keys in this submodule.
pub const ALL: &[&str] = &[
    "status.no_workspace",
    "status.no_terminal",
    "status.summary",
    "status.ssh_fallback",
    "status.zoom",
    "bar.ssh",
    "bar.sidebar_toggle",
    "bar.new_workspace",
    "bar.new_tab",
    "tabs.close",
    "tabs.attention",
    "tabs.progress",
    "tabs.panes",
    "workspace.close",
];
