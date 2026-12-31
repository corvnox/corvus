// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level Corvus tab model with free split panes and widget metadata.

use crate::model::ids::{PaneId, TabId};
use crate::model::sanitize::{sanitize_or, sanitize_text};
use crate::model::split::PaneTree;

/// Maximum display title characters.
pub const MAX_TITLE_CHARS: usize = 64;

/// One top-level terminal tab owning a free split tree of panes.
#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    /// Stable tab identifier.
    pub id: TabId,
    /// Display title (sanitized).
    pub title: String,
    /// Optional accent color (`#rrggbb`) for the tab strip.
    pub accent: Option<String>,
    /// Whether the tab is pinned at the front of the strip.
    pub pinned: bool,
    /// Whether the tab requests attention (bell/notification).
    pub attention: bool,
    /// Optional progress percentage (OSC 9;4).
    pub progress: Option<u8>,
    /// Free split tree of terminal panes.
    pub tree: PaneTree,
    /// Focused pane inside this tab.
    pub active_pane: PaneId,
    /// Whether the focused pane is zoomed to fill the tab.
    pub zoomed: bool,
}

impl Tab {
    /// Creates a tab with one pane.
    #[must_use]
    pub fn new(id: TabId, pane: PaneId, title: &str, accent: Option<String>) -> Self {
        Self {
            id,
            title: sanitize_or(title, MAX_TITLE_CHARS, "Terminal"),
            accent: crate::model::tab::sanitize_accent(accent),
            pinned: false,
            attention: false,
            progress: None,
            tree: PaneTree::new(pane),
            active_pane: pane,
            zoomed: false,
        }
    }

    /// Leaf panes in deterministic layout order.
    #[must_use]
    pub fn panes(&self) -> Vec<PaneId> {
        self.tree.leaves()
    }

    /// Renames the tab with sanitized bounded text.
    pub fn rename(&mut self, title: &str) {
        if let Some(clean) = sanitize_text(title, MAX_TITLE_CHARS) {
            self.title = clean;
        }
    }
}
