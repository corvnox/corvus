// SPDX-License-Identifier: GPL-3.0-or-later

//! Collapsible section chevron drawing with animated phase support.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::ui::icons;

/// Draws a chevron interpolated between collapsed (0) and expanded (1).
pub(super) fn paint(canvas: &mut Canvas, rect: Rect, color: Color, phase: f32, scale: f32) {
    icons::chevron(canvas, rect, color, phase, scale);
}
