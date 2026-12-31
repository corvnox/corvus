// SPDX-License-Identifier: GPL-3.0-or-later

//! Button drawing for secondary, primary, danger and focused states.

use window::ui::{Canvas, Color, UiFont};

use crate::geometry::Rect;

use super::text::{fit_text, label};
use super::widgets::panel;

/// Draws a button with centered label.
pub(crate) fn button(
    canvas: &mut Canvas,
    font: &mut UiFont,
    rect: Rect,
    text: &str,
    fill: Color,
    text_color: Color,
    radius: f32,
) {
    panel(canvas, rect, fill, Color::TRANSPARENT, radius);
    let clipped = fit_text(font, text, rect.width.saturating_sub(12));
    let width = font.measure(&clipped);
    let x = rect.x + ((rect.width.saturating_sub(width)) / 2) as i32;
    let y_center = rect.y + (rect.height / 2) as i32;
    label(canvas, font, &clipped, x, y_center, text_color, rect.width);
}
