// SPDX-License-Identifier: GPL-3.0-or-later

//! Removing leaf panes and collapsing empty splits.

use crate::model::ids::PaneId;

use super::super::error::SplitError;
use super::super::node::{PaneNode, SplitNode};
use super::super::tree::PaneTree;

impl PaneTree {
    /// Removes a leaf pane, collapsing its parent split; refuses the last pane.
    pub fn remove_pane(&mut self, pane: PaneId) -> Result<(), SplitError> {
        if self.leaves().len() <= 1 {
            return Err(if self.contains(pane) {
                SplitError::LastPane
            } else {
                SplitError::PaneNotFound
            });
        }
        let mut removed = false;
        let root = self.root.clone();
        match remove_leaf(root, pane, &mut removed) {
            Some(node) if removed => {
                self.root = node;
                Ok(())
            }
            _ => Err(SplitError::PaneNotFound),
        }
    }
}

fn remove_leaf(node: PaneNode, target: PaneId, removed: &mut bool) -> Option<PaneNode> {
    match node {
        PaneNode::Leaf(pane) if pane == target => {
            *removed = true;
            None
        }
        PaneNode::Leaf(pane) => Some(PaneNode::Leaf(pane)),
        PaneNode::Split(split) => {
            if node_contains(&split.first, target) {
                match remove_leaf(*split.first, target, removed) {
                    Some(first) => Some(PaneNode::Split(SplitNode {
                        first: Box::new(first),
                        ..split
                    })),
                    None => Some(*split.second),
                }
            } else {
                match remove_leaf(*split.second, target, removed) {
                    Some(second) => Some(PaneNode::Split(SplitNode {
                        second: Box::new(second),
                        ..split
                    })),
                    None => Some(*split.first),
                }
            }
        }
    }
}

fn node_contains(node: &PaneNode, target: PaneId) -> bool {
    match node {
        PaneNode::Leaf(pane) => *pane == target,
        PaneNode::Split(split) => {
            node_contains(&split.first, target) || node_contains(&split.second, target)
        }
    }
}
