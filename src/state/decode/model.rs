// SPDX-License-Identifier: GPL-3.0-or-later

//! Restored state container.

use crate::model::sidebar::SidebarModel;
use crate::model::workspace::Workspace;

/// Validated state restored into live models.
#[derive(Clone, Debug, PartialEq)]
pub struct RestoredState {
    /// Restored workspace tabs and specs.
    pub workspace: Workspace,
    /// Restored sidebar favorites/recent/visibility.
    pub sidebar: SidebarModel,
}
