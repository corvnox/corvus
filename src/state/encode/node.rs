// SPDX-License-Identifier: GPL-3.0-or-later

//! Persisting split tree nodes.

use crate::model::split::{Axis, PaneNode};

use super::super::model::{PersistedAxis, PersistedNode};

pub(super) fn persist_node(node: &PaneNode) -> PersistedNode {
    match node {
        PaneNode::Leaf(pane) => PersistedNode::Leaf { pane: pane.get() },
        PaneNode::Split(split) => PersistedNode::Split {
            id: split.id.get(),
            axis: match split.axis {
                Axis::Columns => PersistedAxis::Columns,
                Axis::Rows => PersistedAxis::Rows,
            },
            ratio: split.ratio,
            first: Box::new(persist_node(&split.first)),
            second: Box::new(persist_node(&split.second)),
        },
    }
}
