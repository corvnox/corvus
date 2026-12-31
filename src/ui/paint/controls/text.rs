// SPDX-License-Identifier: GPL-3.0-or-later

//! Text drawing, vertical centering and ellipsis fitting.

use window::ui::{Canvas, Color, UiFont};

/// Draws text vertically centered inside `y_center`, clipped to `max_width`.
pub(crate) fn label(
    canvas: &mut Canvas,
    font: &mut UiFont,
    text: &str,
    x: i32,
    y_center: i32,
    color: Color,
    max_width: u32,
) -> u32 {
    let height = font.height() as i32;
    let y_top = y_center - height / 2;
    let fitted = fit_text(font, text, max_width);
    canvas.text(font, &fitted, x, y_top, color, max_width)
}

/// Truncates `text` with an ellipsis so it fits `max_width` pixels.
pub(crate) fn fit_text(font: &mut UiFont, text: &str, max_width: u32) -> String {
    if max_width == 0 {
        return String::new();
    }
    if font.measure(text) <= max_width {
        return text.to_owned();
    }
    let mut out = String::new();
    let limit = max_width.saturating_sub(font.measure("…"));
    for ch in text.chars() {
        let mut candidate = out.clone();
        candidate.push(ch);
        if font.measure(&candidate) > limit {
            break;
        }
        out = candidate;
    }
    out.push('…');
    out
}
