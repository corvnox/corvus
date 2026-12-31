// SPDX-License-Identifier: GPL-3.0-or-later

//! Tabular-number drawing so counters and badges do not reflow.

use window::ui::{Canvas, Color, UiFont};

use super::text::fit_text;

/// Draws a label with fixed-width digits, vertically centered at `y_center`.
pub(crate) fn label_tabular(
    canvas: &mut Canvas,
    font: &mut UiFont,
    text: &str,
    x: i32,
    y_center: i32,
    color: Color,
    max_width: u32,
) -> u32 {
    let fitted = fit_text(font, text, max_width);
    let digit_w = ('0'..='9')
        .map(|d| font.measure(d.encode_utf8(&mut [0u8; 4])))
        .max()
        .unwrap_or(0)
        .max(1);
    let height = font.height() as i32;
    let y_top = y_center - height / 2;
    let mut pen = x;
    let max_x = x + max_width as i32;
    for ch in fitted.chars() {
        let slot = if ch.is_ascii_digit() {
            digit_w
        } else {
            let mut buf = [0u8; 4];
            font.measure(ch.encode_utf8(&mut buf))
        };
        if pen + slot as i32 > max_x {
            break;
        }
        if ch.is_ascii_digit() {
            let gw = {
                let mut buf = [0u8; 4];
                font.measure(ch.encode_utf8(&mut buf))
            };
            let pad = slot.saturating_sub(gw) / 2;
            canvas.text(
                font,
                ch.encode_utf8(&mut [0u8; 4]),
                pen + pad as i32,
                y_top,
                color,
                slot,
            );
        } else {
            canvas.text(font, ch.encode_utf8(&mut [0u8; 4]), pen, y_top, color, slot);
        }
        pen += slot as i32;
    }
    (pen - x).max(0) as u32
}
