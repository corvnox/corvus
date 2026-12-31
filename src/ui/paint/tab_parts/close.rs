// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab close button vector icon and target.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::ui::icons;

pub(crate) fn paint_close(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    icons::close(canvas, rect, color, scale);
}
