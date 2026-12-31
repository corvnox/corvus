// SPDX-License-Identifier: GPL-3.0-or-later

//! Persisted named layout for a workspace (tabs, split trees and pane specs).

use serde::{Deserialize, Serialize};

use super::tab::PersistedTab;

/// Named layout snapshot scoped to a workspace.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersistedLayout {
    /// Sanitized layout name.
    pub name: String,
    /// Owning workspace id when saved.
    #[serde(default)]
    pub workspace: Option<u32>,
    /// Terminal tabs with split trees and pane specs.
    pub tabs: Vec<PersistedTab>,
}
