// SPDX-License-Identifier: GPL-3.0-or-later

//! Persisted workspace DTO with nested terminal tabs.

use serde::{Deserialize, Serialize};

use super::tab::PersistedTab;

/// Persisted top-level workspace and its terminal tabs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersistedWorkspace {
    /// Workspace id.
    pub id: u32,
    /// Display title.
    pub title: String,
    /// Optional accent color.
    #[serde(default)]
    pub accent: Option<String>,
    /// Active terminal tab id inside this workspace.
    #[serde(default)]
    pub active_tab: Option<u32>,
    /// Terminal tabs with layouts and pane specs.
    pub tabs: Vec<PersistedTab>,
}
