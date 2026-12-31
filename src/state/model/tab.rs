// SPDX-License-Identifier: GPL-3.0-or-later

//! Persisted tab, split tree node and pane spec DTOs.

use serde::{Deserialize, Serialize};

/// Persisted tab metadata, split tree and pane specs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersistedTab {
    /// Tab id.
    pub id: u32,
    /// Display title.
    pub title: String,
    /// Optional accent color.
    #[serde(default)]
    pub accent: Option<String>,
    /// Pinned flag.
    #[serde(default)]
    pub pinned: bool,
    /// Active pane id.
    pub active_pane: u32,
    /// Zoomed flag.
    #[serde(default)]
    pub zoomed: bool,
    /// Split tree root.
    pub root: PersistedNode,
    /// Pane specs belonging to this tab.
    pub panes: Vec<PersistedPane>,
}

/// Persisted split tree node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PersistedNode {
    /// Leaf referencing a pane id.
    Leaf {
        /// Pane id.
        pane: u32,
    },
    /// Directional split.
    Split {
        /// Split id.
        id: u32,
        /// `columns` or `rows`.
        axis: PersistedAxis,
        /// Ratio of the first child.
        ratio: f32,
        /// First child.
        first: Box<PersistedNode>,
        /// Second child.
        second: Box<PersistedNode>,
    },
}

/// Split axis for persisted state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PersistedAxis {
    /// Side by side.
    Columns,
    /// Stacked.
    Rows,
}

/// Persisted terminal pane specification.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersistedPane {
    /// Pane id.
    pub id: u32,
    /// `local` or `ssh`.
    pub kind: PersistedKind,
    /// Optional local cwd.
    #[serde(default)]
    pub cwd: Option<String>,
    /// Optional SSH profile name.
    #[serde(default)]
    pub ssh_profile: Option<String>,
    /// Optional shell profile name.
    #[serde(default)]
    pub shell_profile: Option<String>,
    /// Optional explicit program.
    #[serde(default)]
    pub program: Option<String>,
    /// Optional explicit argv.
    #[serde(default)]
    pub args: Vec<String>,
}

/// Persisted pane origin kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PersistedKind {
    /// Local shell/profile.
    Local,
    /// SSH profile (restored as pending, never auto-connected).
    Ssh,
}
