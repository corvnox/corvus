// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility node model with tree/tab semantics.

use crate::geometry::Rect;

/// Semantic roles used by the Corvus accessibility model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum A11yRole {
    /// Application window root.
    Window,
    /// Hierarchical workspace tree.
    Tree,
    /// One tree item (workspace or terminal row).
    TreeItem,
    /// Tab strip container.
    TabList,
    /// One tab.
    Tab,
    /// Active tab content panel.
    TabPanel,
    /// Terminal pane.
    Terminal,
    /// Dialog/overlay container.
    Dialog,
    /// Button control.
    Button,
    /// Text/status line.
    Text,
    /// Menu container/item.
    Menu,
    /// Menu entry.
    MenuItem,
    /// Status bar.
    Status,
}

/// One flat semantic node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct A11yNode {
    /// Stable deterministic id.
    pub id: String,
    /// Semantic role.
    pub role: A11yRole,
    /// Accessible name.
    pub name: String,
    /// Longer state/description summary.
    pub description: String,
    /// Expand/collapse state when applicable.
    pub expanded: Option<bool>,
    /// Selected/active state.
    pub selected: bool,
    /// Keyboard focused state.
    pub focused: bool,
    /// Bounds in physical pixels when available.
    pub bounds: Option<Rect>,
}

/// Flat accessibility tree snapshot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct A11yTree {
    /// Nodes in deterministic order.
    pub nodes: Vec<A11yNode>,
}

impl A11yTree {
    /// Finds a node by id.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<&A11yNode> {
        self.nodes.iter().find(|node| node.id == id)
    }

    /// Counts nodes with `role`.
    #[must_use]
    pub fn count(&self, role: A11yRole) -> usize {
        self.nodes.iter().filter(|node| node.role == role).count()
    }
}
