// SPDX-License-Identifier: GPL-3.0-or-later

//! Decoding persisted split tree nodes with depth and uniqueness checks.

use std::collections::BTreeSet;

use crate::model::ids::{PaneId, SplitId};
use crate::model::split::{Axis, MAX_SPLIT_DEPTH, PaneNode, SplitNode, clamp_ratio};

use super::super::error::StateError;
use super::super::model::{PersistedAxis, PersistedNode};

pub(super) fn decode_node(
    node: &PersistedNode,
    depth: usize,
    splits: &mut BTreeSet<u32>,
    leaves: &mut BTreeSet<u32>,
) -> Result<PaneNode, StateError> {
    if depth > MAX_SPLIT_DEPTH {
        return Err(StateError::Invalid("split tree too deep".into()));
    }
    match node {
        PersistedNode::Leaf { pane } => {
            if *pane == 0 || !leaves.insert(*pane) {
                return Err(StateError::Invalid("invalid tree leaf".into()));
            }
            Ok(PaneNode::Leaf(PaneId::new(*pane)))
        }
        PersistedNode::Split {
            id,
            axis,
            ratio,
            first,
            second,
        } => {
            if *id == 0 || !splits.insert(*id) || !ratio.is_finite() {
                return Err(StateError::Invalid("invalid split node".into()));
            }
            let first = Box::new(decode_node(first, depth + 1, splits, leaves)?);
            let second = Box::new(decode_node(second, depth + 1, splits, leaves)?);
            Ok(PaneNode::Split(SplitNode {
                id: SplitId::new(*id),
                axis: match axis {
                    PersistedAxis::Columns => Axis::Columns,
                    PersistedAxis::Rows => Axis::Rows,
                },
                ratio: clamp_ratio(*ratio),
                first,
                second,
            }))
        }
    }
}
