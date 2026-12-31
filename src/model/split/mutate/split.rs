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
        self.split_pane_with(target, axis, new_pane, max_panes, false)
    }

    /// Splits `target` placing `new_pane` before or after it.
    pub fn split_pane_with(
        &mut self,
        target: PaneId,
        axis: Axis,
        new_pane: PaneId,
        max_panes: usize,
        new_first: bool,
    ) -> Result<SplitId, SplitError> {
        if self.leaves().len() >= max_panes {
            return Err(SplitError::PaneLimit);
        }
        let id = SplitId::new(self.next_split.max(1));
        self.next_split = id.get().saturating_add(1).max(1);
        let req = Insert {
            target,
            axis,
            new_pane,
            id,
            new_first,
        };
        let mut inserted = false;
        self.root = insert_split(self.root.clone(), req, &mut inserted);
        if !inserted {
            return Err(SplitError::PaneNotFound);
        }
        if !self.is_valid(max_panes) {
            return Err(SplitError::TooDeep);
        }
        Ok(id)
    }
}

#[derive(Clone, Copy)]
struct Insert {
    target: PaneId,
    axis: Axis,
    new_pane: PaneId,
    id: SplitId,
    new_first: bool,
}

fn insert_split(node: PaneNode, req: Insert, inserted: &mut bool) -> PaneNode {
    match node {
        PaneNode::Leaf(pane) if pane == req.target => {
            *inserted = true;
            let (first, second) = if req.new_first {
                (req.new_pane, pane)
            } else {
                (pane, req.new_pane)
            };
            PaneNode::Split(SplitNode {
                id: req.id,
                axis: req.axis,
                ratio: 0.5,
                first: Box::new(PaneNode::Leaf(first)),
                second: Box::new(PaneNode::Leaf(second)),
            })
        }
        PaneNode::Leaf(pane) => PaneNode::Leaf(pane),
        PaneNode::Split(mut split) => {
            split.first = Box::new(insert_split(*split.first, req, inserted));
            if !*inserted {
                split.second = Box::new(insert_split(*split.second, req, inserted));
            }
            PaneNode::Split(split)
        }
    }
}
