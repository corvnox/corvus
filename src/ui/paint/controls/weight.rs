// SPDX-License-Identifier: GPL-3.0-or-later

//! Text weight rendering for active/inactive chrome labels.

use window::ui::{Canvas, Color, UiFont};

use super::text::{fit_text, label};

/// Logical text weight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextWeight {
    /// Regular body weight.
    Regular,
    /// Medium (inactive tabs/workspaces, 500).
    Medium,
    /// Strong (active tabs/workspaces, 650).
    Strong,
}

/// Draws weight-emphasized text vertically centered at `y_center`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn label_weighted(
    canvas: &mut Canvas,
    font: &mut UiFont,
    text: &str,
    x: i32,
    y_center: i32,
    color: Color,
    max_width: u32,
    weight: TextWeight,
) -> u32 {
    if weight == TextWeight::Regular {
        return label(canvas, font, text, x, y_center, color, max_width);
    }
    let reserve = max_width.saturating_sub(1);
    let fitted = fit_text(font, text, reserve);
    let height = font.height() as i32;
    let y_top = y_center - height / 2;
    let advance = canvas.text(font, &fitted, x, y_top, color, reserve);
    let alpha = match weight {
        TextWeight::Medium => 90,
        TextWeight::Strong => 165,
        TextWeight::Regular => 0,
    };
    let _ = canvas.text(
        font,
        &fitted,
        x + 1,
        y_top,
        color.with_alpha(alpha),
        reserve,
    );
    advance
}
