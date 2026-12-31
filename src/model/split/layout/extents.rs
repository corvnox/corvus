// SPDX-License-Identifier: GPL-3.0-or-later

//! Safe rounded extent splitting for layout.

pub(super) fn split_extent(available: u32, ratio: f32) -> u32 {
    if available <= 1 {
        return available;
    }
    let raw = (available as f32 * ratio).round();
    if !raw.is_finite() {
        return available / 2;
    }
    (raw as u32).clamp(1, available - 1)
}
