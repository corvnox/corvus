// SPDX-License-Identifier: GPL-3.0-or-later

//! Recursive split layout geometry and axis extent computation.

use crate::geometry::Rect;
use crate::model::split::node::{Axis, PaneNode};

use super::super::tree::PaneTree;
use super::types::{Divider, PaneSlot, SplitLayout};

/// Computes all leaf rectangles and dividers, reserving `divider_px` between
/// split children.
#[must_use]
pub fn layout_tree(tree: &PaneTree, area: Rect, divider_px: u32) -> SplitLayout {
    let mut out = SplitLayout::default();
    if area.is_empty() {
        return out;
    }
    walk(tree.root(), area, divider_px, &mut out);
    out
}

fn walk(node: &PaneNode, area: Rect, divider_px: u32, out: &mut SplitLayout) {
    match node {
        PaneNode::Leaf(pane) => out.slots.push(PaneSlot {
            pane: *pane,
            rect: area,
        }),
        PaneNode::Split(split) => {
            let (first, divider, second) = split_rect(area, split.axis, split.ratio, divider_px);
            out.dividers.push(Divider {
                split: split.id,
                axis: split.axis,
                area,
                rect: divider,
            });
            walk(&split.first, first, divider_px, out);
            walk(&split.second, second, divider_px, out);
        }
    }
}

fn split_rect(area: Rect, axis: Axis, ratio: f32, divider_px: u32) -> (Rect, Rect, Rect) {
    let ratio = if ratio.is_finite() {
        ratio.clamp(0.02, 0.98)
    } else {
        0.5
    };
    match axis {
        Axis::Columns => {
            let divider_px = divider_px.min(area.width.saturating_sub(1));
            let available = area.width.saturating_sub(divider_px);
            let first_w = super::extents::split_extent(available, ratio);
            let divider = Rect::new(area.x + first_w as i32, area.y, divider_px, area.height);
            let second_w = available.saturating_sub(first_w);
            let second_x = area.x + (first_w + divider_px) as i32;
            (
                Rect::new(area.x, area.y, first_w, area.height),
                divider,
                Rect::new(second_x, area.y, second_w, area.height),
            )
        }
        Axis::Rows => {
            let divider_px = divider_px.min(area.height.saturating_sub(1));
            let available = area.height.saturating_sub(divider_px);
            let first_h = super::extents::split_extent(available, ratio);
            let divider = Rect::new(area.x, area.y + first_h as i32, area.width, divider_px);
            let second_h = available.saturating_sub(first_h);
            let second_y = area.y + (first_h + divider_px) as i32;
            (
                Rect::new(area.x, area.y, area.width, first_h),
                divider,
                Rect::new(area.x, second_y, area.width, second_h),
            )
        }
    }
}
