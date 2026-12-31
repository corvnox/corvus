// SPDX-License-Identifier: GPL-3.0-or-later

//! Restored state container.

use crate::model::sidebar::SidebarModel;
use crate::model::workspace::Workspace;

/// Validated state restored into live models.
#[derive(Clone, Debug, PartialEq)]
pub struct RestoredState {
    /// Restored workspaces, terminal tabs and specs.
    pub workspace: Workspace,
    /// Restored sidebar favorites/recent/visibility.
    pub sidebar: SidebarModel,
    /// Restored logical window size.
    pub window_size: Option<(u32, u32)>,
}
