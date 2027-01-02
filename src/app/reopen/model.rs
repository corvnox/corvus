// SPDX-License-Identifier: GPL-3.0-or-later

//! Closed tab/workspace snapshot entries.

use crate::model::ids::WorkspaceId;
use crate::state::{PersistedTab, PersistedWorkspace};

/// Recently closed session snapshot.
#[derive(Clone, Debug)]
pub enum ClosedItem {
    /// Closed workspace tabs and specs.
    Workspace(PersistedWorkspace),
    /// Closed tab belonging to an optional workspace.
    Tab {
        /// Original/likely workspace.
        workspace: Option<WorkspaceId>,
        /// Tab snapshot.
        tab: PersistedTab,
    },
}
