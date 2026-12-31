// SPDX-License-Identifier: GPL-3.0-or-later

//! Panels, buttons and input fields.

use window::ui::{Canvas, Color, UiFont};

use crate::geometry::Rect;
use crate::ui::palette::Palette;

use super::text::{fit_text, label};

/// Draws a rounded panel background with optional border.
pub(crate) fn panel(canvas: &mut Canvas, rect: Rect, fill: Color, border: Color, radius: f32) {
    let x = rect.x as f32;
    let y = rect.y as f32;
    let w = rect.width as f32;
    let h = rect.height as f32;
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    canvas.rounded_rect(x, y, w, h, radius, fill);
    if border.a > 0 {
        canvas.rounded_rect_stroke(x, y, w, h, radius, 1.0, border);
    }
}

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

/// Draws an input field with optional focus border.
pub(crate) fn field(
    canvas: &mut Canvas,
    font: &mut UiFont,
    rect: Rect,
    value: &str,
    focused: bool,
    placeholder: &str,
    palette: &Palette,
) {
    let fill = palette.control_bg();
    let border = if focused {
        palette.focus_ring
    } else {
        palette.border
    };
    panel(
        canvas,
        rect,
        fill,
        border,
        (rect.height as f32 * 0.18).min(8.0),
    );
    let color = if value.is_empty() {
        palette.muted
    } else {
        palette.fg
    };
    let shown = if value.is_empty() { placeholder } else { value };
    let y_center = rect.y + (rect.height / 2) as i32;
    label(
        canvas,
        font,
        shown,
        rect.x + 8,
        y_center,
        color,
        rect.width.saturating_sub(16),
    );
}
