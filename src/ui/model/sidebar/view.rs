// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar paint input aggregate.

use crate::model::profile::ShellProfile;
use crate::model::sidebar::{SidebarItem, SidebarModel};
use crate::ssh::SshCollection;

use super::inline::InlineRenameView;
use super::row::SidebarRow;

/// Sidebar paint input.
pub struct SidebarView {
    /// Sidebar model (favorites/recent/query/collapsed/visibility).
    pub model: SidebarModel,
    /// SSH collection views and diagnostics.
    pub ssh: SshCollection,
    /// Configured local profiles.
    pub profiles: Vec<ShellProfile>,
    /// Flattened workspace/terminal rows after filtering.
    pub rows: Vec<SidebarRow>,
    /// Current hovered sidebar item when any.
    pub hover: Option<SidebarItem>,
    /// Currently pressed sidebar item when any.
    pub pressed: Option<SidebarItem>,
    /// Inline rename field when editing.
    pub inline_rename: Option<InlineRenameView>,
    /// Whether the search field has keyboard focus.
    pub search_focused: bool,
    /// Whether SSH UI should be visible.
    pub ssh_visible: bool,
}
