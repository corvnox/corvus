// SPDX-License-Identifier: GPL-3.0-or-later

//! Inline rename paint view.

use crate::model::ids::{TabId, WorkspaceId};

/// Inline rename field shown in a workspace or terminal row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineRenameView {
    /// Workspace row being renamed.
    pub workspace: Option<WorkspaceId>,
    /// Terminal tab row being renamed.
    pub tab: Option<TabId>,
    /// Current text buffer.
    pub value: String,
}
