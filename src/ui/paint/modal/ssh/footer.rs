// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH modal helper badge and error/diagnostics footer.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::model::SshView;
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

pub(super) fn paint_helper(
    canvas: &mut Canvas,
    view: &SshView,
    rect: Rect,
    pad: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    if let Some(helper) = &view.helper {
        let scale = (rect.height as f32 / 560.0).clamp(0.5, 2.0);
        let text = format!("helper: {helper}");
        let width = fonts.small.measure(&text);
        controls::label(
            canvas,
            &mut fonts.small,
            &text,
            rect.right() - pad - (34.0 * scale) as i32 - width as i32,
            rect.y + pad + 8,
            palette.muted,
            width + 4,
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_footer(
    canvas: &mut Canvas,
    view: &SshView,
    rect: Rect,
    pad: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) {
    let inner_w = rect.width.saturating_sub(pad as u32 * 2);
    let y = rect.bottom() - pad - (18.0 * scale) as i32;
    if let Some(error) = &view.error {
        controls::label(
            canvas,
            &mut fonts.small,
            error,
            rect.x + pad,
            y,
            palette.danger,
            inner_w,
        );
    } else if let Some(diag) = view.diagnostics.first() {
        controls::label(
            canvas,
            &mut fonts.small,
            diag,
            rect.x + pad,
            y,
            palette.warning,
            inner_w,
        );
    }
}
