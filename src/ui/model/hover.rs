// SPDX-License-Identifier: GPL-3.0-or-later

//! Persistent pointer hover state for chrome controls.

use crate::model::ids::{SplitId, TabId, WorkspaceId};

/// Hoverable chrome button identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChromeButton {
    /// Workspace bar sidebar toggle.
    SidebarToggle,
    /// Workspace bar new workspace button.
    NewWorkspace,
    /// Terminal strip new tab button.
    NewTab,
    /// Workspace bar SSH manager button.
    ManageSsh,
    /// Sidebar quick new-workspace action.
    SidebarNewWorkspace,
    /// Sidebar quick new-terminal action.
    SidebarNewTerminal,
    /// Sidebar collapse/expand all action.
    SidebarToggleAll,
    /// Top bar quick-open/palette button.
    QuickOpen,
    /// Top bar workspace files button.
    Files,
    /// Top bar settings button.
    Settings,
    /// Top bar welcome/help button.
    Welcome,
}

/// Pointer hover state for workspace bar, tabs, dividers and buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct ChromeHover {
    pub workspace: Option<WorkspaceId>,
    pub tab: Option<TabId>,
    pub divider: Option<SplitId>,
    pub button: Option<ChromeButton>,
    pub workspace_close: Option<WorkspaceId>,
    pub tab_close: Option<TabId>,
    pub pressed_workspace: Option<WorkspaceId>,
    pub pressed_tab: Option<TabId>,
    pub pressed_button: Option<ChromeButton>,
    pub sidebar_resize: bool,
    pub drag_divider: Option<SplitId>,
    pub sidebar_resizing: bool,
}
