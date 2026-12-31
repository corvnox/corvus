// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane tree read-only queries: leaves, containment, splits and validity.

use crate::model::ids::{PaneId, SplitId};

use super::super::node::{MAX_SPLIT_DEPTH, PaneNode, SplitNode};
use super::model::PaneTree;

impl PaneTree {
    /// All leaf panes in deterministic left-to-right/top-to-bottom order.
    #[must_use]
    pub fn leaves(&self) -> Vec<PaneId> {
        let mut out = Vec::new();
        collect_leaves(&self.root, &mut out);
        out
    }

    /// Whether `pane` is a leaf of this tree.
    #[must_use]
    pub fn contains(&self, pane: PaneId) -> bool {
        contains(&self.root, pane)
    }

    /// Finds the split node with `id`.
    #[must_use]
    pub fn split(&self, id: SplitId) -> Option<&SplitNode> {
        find_split(&self.root, id)
    }

    /// Current clamped ratio of split `id`.
    #[must_use]
    pub fn ratio(&self, id: SplitId) -> Option<f32> {
        self.split(id).map(|node| node.ratio)
    }

    /// Whether the tree respects depth and leaf count bounds.
    #[must_use]
    pub fn is_valid(&self, max_leaves: usize) -> bool {
        self.leaves().len() <= max_leaves && depth(&self.root, 0) <= MAX_SPLIT_DEPTH
    }
}

fn collect_leaves(node: &PaneNode, out: &mut Vec<PaneId>) {
    match node {
        PaneNode::Leaf(pane) => out.push(*pane),
        PaneNode::Split(split) => {
            collect_leaves(&split.first, out);
            collect_leaves(&split.second, out);
        }
    }
}

fn contains(node: &PaneNode, pane: PaneId) -> bool {
    match node {
        PaneNode::Leaf(id) => *id == pane,
        PaneNode::Split(split) => contains(&split.first, pane) || contains(&split.second, pane),
    }
}

fn find_split(node: &PaneNode, id: SplitId) -> Option<&SplitNode> {
    match node {
        PaneNode::Leaf(_) => None,
        PaneNode::Split(split) => {
            if split.id == id {
                Some(split)
            } else {
                find_split(&split.first, id).or_else(|| find_split(&split.second, id))
            }
        }
    }
}

fn depth(node: &PaneNode, current: usize) -> usize {
    match node {
        PaneNode::Leaf(_) => current,
        PaneNode::Split(split) => {
            depth(&split.first, current + 1).max(depth(&split.second, current + 1))
        }
    }
}
