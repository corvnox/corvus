// SPDX-License-Identifier: GPL-3.0-or-later

//! PaneTree struct and constructors.

use crate::model::ids::PaneId;

use super::super::node::PaneNode;

/// Binary split tree for free pane divisions; leaves hold pane identifiers.
#[derive(Clone, Debug, PartialEq)]
pub struct PaneTree {
    pub(crate) root: PaneNode,
    pub(crate) next_split: u32,
}

impl PaneTree {
    /// Creates a tree holding a single pane.
    #[must_use]
    pub fn new(pane: PaneId) -> Self {
        Self {
            root: PaneNode::Leaf(pane),
            next_split: 1,
        }
    }

    /// Builds a tree from an existing root and split counter (validated state).
    #[must_use]
    pub fn from_root(root: PaneNode, next_split: u32) -> Self {
        Self {
            root,
            next_split: next_split.max(1),
        }
    }

    /// Root node for layout and persistence.
    #[must_use]
    pub const fn root(&self) -> &PaneNode {
        &self.root
    }

    /// Next free split counter value.
    #[must_use]
    pub const fn next_split(&self) -> u32 {
        self.next_split
    }
}
