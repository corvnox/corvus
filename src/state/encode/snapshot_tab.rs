// SPDX-License-Identifier: GPL-3.0-or-later

//! Capturing a single terminal tab for closed-tab reopen history.

use crate::model::ids::TabId;
use crate::model::workspace::Workspace;

use super::super::model::PersistedTab;
use super::tab::persist_tab;

/// Captures one tab (title, split tree and specs) as a persisted DTO.
#[must_use]
pub fn snapshot_tab(workspace: &Workspace, tab_id: TabId) -> Option<PersistedTab> {
    let tab = workspace.tab(tab_id)?;
    Some(persist_tab(workspace, tab))
}
