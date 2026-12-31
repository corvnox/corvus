// SPDX-License-Identifier: GPL-3.0-or-later

//! Split ratio updates with model clamping.

use crate::model::ids::SplitId;

use super::super::error::SplitError;
use super::super::node::{PaneNode, clamp_ratio};
use super::super::tree::PaneTree;

impl PaneTree {
    /// Sets a split ratio, clamped into the model range.
    pub fn set_ratio(&mut self, id: SplitId, ratio: f32) -> Result<f32, SplitError> {
        let clamped = clamp_ratio(ratio);
        let mut found = false;
        self.root = update_ratio(self.root.clone(), id, clamped, &mut found);
        if found {
            Ok(clamped)
        } else {
            Err(SplitError::SplitNotFound)
        }
    }
}

fn update_ratio(node: PaneNode, id: SplitId, ratio: f32, found: &mut bool) -> PaneNode {
    match node {
        PaneNode::Leaf(pane) => PaneNode::Leaf(pane),
        PaneNode::Split(mut split) => {
            if split.id == id {
                split.ratio = ratio;
                *found = true;
                return PaneNode::Split(split);
            }
            let first = update_ratio(*split.first, id, ratio, found);
            split.first = Box::new(first);
            if !*found {
                let second = update_ratio(*split.second, id, ratio, found);
                split.second = Box::new(second);
            }
            PaneNode::Split(split)
        }
    }
}
