// SPDX-License-Identifier: GPL-3.0-or-later

//! Dragging math for split dividers with minimum usable pane clamps.

use crate::geometry::Rect;

use super::node::Axis;

/// Converts a pointer position into a clamped split ratio so both sides keep
/// at least `min_pane_px` physical pixels when the split has room for it.
#[must_use]
pub fn ratio_for_pointer(
    area: Rect,
    axis: Axis,
    divider_px: u32,
    pointer: (f64, f64),
    min_pane_px: u32,
) -> f32 {
    match axis {
        Axis::Columns => ratio_axis(area.x, area.width, divider_px, pointer.0, min_pane_px),
        Axis::Rows => ratio_axis(area.y, area.height, divider_px, pointer.1, min_pane_px),
    }
}

fn ratio_axis(start: i32, extent: u32, divider_px: u32, pointer: f64, min_pane_px: u32) -> f32 {
    let divider_px = divider_px.min(extent.saturating_sub(1));
    let available = extent.saturating_sub(divider_px);
    if available == 0 {
        return 0.5;
    }
    let half = f64::from(divider_px) / 2.0;
    let raw = (pointer - f64::from(start) - half) / f64::from(available);
    if !raw.is_finite() {
        return 0.5;
    }
    let min_ratio = f64::from(min_pane_px.min(available / 2)) / f64::from(available);
    let low = min_ratio.max(0.05);
    let high = (1.0 - min_ratio).min(0.95);
    let clamped = raw.clamp(low.min(high), high.max(low));
    clamped as f32
}

/// Computes clamped ratio bounds for a split with a minimum pane size.
#[must_use]
pub fn ratio_bounds(extent: u32, divider_px: u32, min_pane_px: u32) -> (f32, f32) {
    let available = extent.saturating_sub(divider_px.min(extent.saturating_sub(1)));
    if available < 2 {
        return (0.5, 0.5);
    }
    let min_ratio = f64::from(min_pane_px.min(available / 2)) / f64::from(available);
    let low = min_ratio.max(0.05);
    let high = (1.0 - min_ratio).min(0.95);
    if low <= high {
        (low as f32, high as f32)
    } else {
        (0.5, 0.5)
    }
}
