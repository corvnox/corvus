// SPDX-License-Identifier: GPL-3.0-or-later

//! Detached sessions overlay painting with selection and hints.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::icons;
use crate::ui::model::{ChromeModel, DetachedView};
use crate::ui::palette::Palette;

use super::controls::{self, TextWeight};
use super::detached_rows;

/// Paints the detached sessions overlay and records hit regions.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &DetachedView,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let width = ((560.0 * s).round() as u32)
        .min(model.width.saturating_sub(32))
        .max(300);
    let height = ((420.0 * s).round() as u32)
        .min(model.height.saturating_sub(32))
        .max(220);
    let x = ((model.width.saturating_sub(width)) / 2) as i32;
    let y = ((model.height.saturating_sub(height)) / 2) as i32;
    let rect = Rect::new(x, y, width, height);
    hit.detached_panel = Some(rect);
    controls::panel(
        canvas,
        rect,
        palette.popup_bg,
        palette.focus_ring,
        (10.0 * s).max(4.0),
    );
    let pad = (14.0 * s).round().max(7.0) as i32;
    let center = rect.y + pad + (10.0 * s) as i32;
    controls::label_weighted(
        canvas,
        &mut fonts.title,
        &view.title,
        rect.x + pad,
        center,
        palette.tab_active_fg,
        width.saturating_sub((pad as u32) * 2 + 32),
        TextWeight::Strong,
    );
    let close = Rect::new(rect.right() - pad - 24, center - 12, 24, 24);
    icons::close(canvas, close, palette.muted, s);
    hit.detached_close = Some(close);
    let inner_w = width.saturating_sub((pad as u32) * 2);
    let hint_y = rect.bottom() - pad - (8.0 * s) as i32;
    let y = center + (20.0 * s) as i32;
    detached_rows::paint(
        canvas, hit, view, rect, pad, inner_w, y, hint_y, palette, fonts, s,
    );
    controls::label(
        canvas,
        &mut fonts.small,
        &view.hint,
        rect.x + pad,
        hint_y,
        palette.muted,
        inner_w,
    );
}
