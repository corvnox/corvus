// SPDX-License-Identifier: GPL-3.0-or-later

//! Splitting a leaf pane node with a new child.

use crate::model::ids::{PaneId, SplitId};

use super::super::error::SplitError;
use super::super::node::{Axis, PaneNode, SplitNode};
use super::super::tree::PaneTree;

impl PaneTree {
    /// Splits `target` placing `new_pane` as the second child; returns the split id.
    pub fn split_pane(
        &mut self,
        target: PaneId,
        axis: Axis,
        new_pane: PaneId,
        max_panes: usize,
    ) -> Result<SplitId, SplitError> {
        if self.leaves().len() >= max_panes {
            return Err(SplitError::PaneLimit);
        }
        let id = SplitId::new(self.next_split.max(1));
        self.next_split = id.get().saturating_add(1).max(1);
        let mut inserted = false;
        self.root = insert_split(self.root.clone(), target, axis, new_pane, id, &mut inserted);
        if !inserted {
            return Err(SplitError::PaneNotFound);
        }
        if !self.is_valid(max_panes) {
            return Err(SplitError::TooDeep);
        }
        Ok(id)
    }
}

fn insert_split(
    node: PaneNode,
    target: PaneId,
    axis: Axis,
    new_pane: PaneId,
    id: SplitId,
    inserted: &mut bool,
) -> PaneNode {
    match node {
        PaneNode::Leaf(pane) if pane == target => {
            *inserted = true;
            PaneNode::Split(SplitNode {
                id,
                axis,
                ratio: 0.5,
                first: Box::new(PaneNode::Leaf(pane)),
                second: Box::new(PaneNode::Leaf(new_pane)),
            })
        }
        PaneNode::Leaf(pane) => PaneNode::Leaf(pane),
        PaneNode::Split(mut split) => {
            split.first = Box::new(insert_split(
                *split.first,
                target,
                axis,
                new_pane,
                id,
                inserted,
            ));
            if !*inserted {
                split.second = Box::new(insert_split(
                    *split.second,
                    target,
                    axis,
                    new_pane,
                    id,
                    inserted,
                ));
            }
            PaneNode::Split(split)
        }
    }
}
