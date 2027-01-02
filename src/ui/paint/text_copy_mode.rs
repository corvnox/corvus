// SPDX-License-Identifier: GPL-3.0-or-later

//! Copy-mode banner painting over the active pane.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{keys, text};
use crate::ui::fonts::UiFonts;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::controls;

pub(super) fn paint(
    canvas: &mut Canvas,
    pane: Rect,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let scale = model.scale;
    let width = ((300.0 * scale) as u32)
        .min(pane.width.saturating_sub(16))
        .max(100);
    let height = (24.0 * scale).round().max(20.0) as u32;
    let rect = Rect::new(
        pane.x + (8.0 * scale) as i32,
        pane.y + (8.0 * scale) as i32,
        width,
        height,
    );
    controls::panel(
        canvas,
        rect,
        palette.popup_bg,
        palette.accent,
        (5.0 * scale).max(3.0),
    );
    let title = text(model.lang, keys::text::COPY_MODE_TITLE);
    let hint = text(model.lang, keys::text::COPY_MODE_HINT);
    controls::label(
        canvas,
        &mut fonts.small,
        title,
        rect.x + 8,
        rect.y + height as i32 / 2,
        palette.accent,
        width.saturating_sub(16),
    );
    controls::label(
        canvas,
        &mut fonts.small,
        hint,
        rect.x + 8,
        rect.bottom() + (4.0 * scale).max(3.0) as i32,
        palette.muted,
        width.saturating_sub(16),
    );
}
