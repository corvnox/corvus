// SPDX-License-Identifier: GPL-3.0-or-later

use crate::geometry::Rect;
use crate::model::ids::{PaneId, SplitId};

use super::*;

#[test]
fn split_remove_and_layout_handle_free_divisions() {
    let mut tree = PaneTree::new(PaneId::new(1));
    let split = tree
        .split_pane(PaneId::new(1), Axis::Columns, PaneId::new(2), 32)
        .expect("split");
    tree.split_pane(PaneId::new(2), Axis::Rows, PaneId::new(3), 32)
        .expect("nested");
    assert_eq!(
        tree.leaves(),
        vec![PaneId::new(1), PaneId::new(2), PaneId::new(3)]
    );
    let layout = layout_tree(&tree, Rect::new(0, 0, 300, 200), 4);
    assert_eq!(layout.slots.len(), 3);
    assert_eq!(layout.dividers.len(), 2);
    assert_eq!(tree.ratio(split), Some(0.5));
    tree.remove_pane(PaneId::new(3)).expect("remove");
    assert_eq!(tree.leaves(), vec![PaneId::new(1), PaneId::new(2)]);
    assert!(matches!(tree.remove_pane(PaneId::new(1)), Ok(())));
    assert_eq!(tree.leaves(), vec![PaneId::new(2)]);
    assert_eq!(tree.remove_pane(PaneId::new(2)), Err(SplitError::LastPane));
}

#[test]
fn ratio_clamps_and_drag_respects_min_pane() {
    let mut tree = PaneTree::new(PaneId::new(1));
    let split = tree
        .split_pane(PaneId::new(1), Axis::Columns, PaneId::new(2), 32)
        .expect("split");
    assert_eq!(tree.set_ratio(split, 0.0).expect("clamp"), MIN_RATIO);
    assert_eq!(tree.set_ratio(split, 9.0).expect("clamp"), MAX_RATIO);
    assert_eq!(tree.set_ratio(split, f32::NAN).expect("nan"), 0.5);
    let area = Rect::new(0, 0, 400, 100);
    let ratio = ratio_for_pointer(area, Axis::Columns, 4, (2.0, 50.0), 80);
    assert!((0.2..=0.21).contains(&ratio));
    let (low, high) = ratio_bounds(400, 4, 80);
    assert!(low > 0.0 && high < 1.0 && low <= high);
    let layout = layout_tree(&tree, area, 4);
    assert_eq!(
        layout.slots[0].rect.width + layout.slots[1].rect.width + 4,
        400
    );
}

#[test]
fn pane_limit_and_missing_ids_are_rejected() {
    let mut tree = PaneTree::new(PaneId::new(1));
    assert_eq!(
        tree.split_pane(PaneId::new(1), Axis::Rows, PaneId::new(2), 1),
        Err(SplitError::PaneLimit)
    );
    assert_eq!(
        tree.split_pane(PaneId::new(9), Axis::Rows, PaneId::new(2), 4),
        Err(SplitError::PaneNotFound)
    );
    assert_eq!(
        tree.set_ratio(SplitId::new(77), 0.5),
        Err(SplitError::SplitNotFound)
    );
}
