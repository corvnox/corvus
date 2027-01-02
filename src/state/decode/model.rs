// SPDX-License-Identifier: GPL-3.0-or-later

//! Restored state container.

use crate::model::sidebar::SidebarModel;
use crate::model::workspace::Workspace;
use crate::state::model::PersistedLayout;

/// Validated state restored into live models.
#[derive(Clone, Debug, PartialEq)]
pub struct RestoredState {
    /// Restored workspaces, terminal tabs and specs.
    pub workspace: Workspace,
    /// Restored sidebar favorites/recent/visibility.
    pub sidebar: SidebarModel,
    /// Restored logical window size.
    pub window_size: Option<(u32, u32)>,
    /// Validated saved layouts.
    pub layouts: Vec<PersistedLayout>,
    /// Bounded recent palette action identifiers.
    pub recent_actions: Vec<String>,
    /// Validated logical window position.
    pub window_pos: Option<(i32, i32)>,
    /// Validated default layout reference.
    pub default_layout: Option<String>,
    /// Whether the UI 3 welcome/onboarding overlay was already shown.
    pub welcome_seen: bool,
}
