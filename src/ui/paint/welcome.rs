// SPDX-License-Identifier: GPL-3.0-or-later

//! Welcome/first-run overlay: quick actions, recents, cheatsheet and hints.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::icons;
use crate::ui::model::{ChromeModel, WelcomeView};
use crate::ui::palette::Palette;

use super::controls::{self, TextWeight};
use super::welcome_left::paint_left;
use super::welcome_right::paint_right;

/// Paints the welcome overlay and records hit regions.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &WelcomeView,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let width = ((720.0 * s).round() as u32)
        .min(model.width.saturating_sub(32))
        .max(320);
    let height = ((470.0 * s).round() as u32)
        .min(model.height.saturating_sub(32))
        .max(240);
    let x = ((model.width.saturating_sub(width)) / 2) as i32;
    let y = ((model.height.saturating_sub(height)) / 2) as i32;
    let rect = Rect::new(x, y, width, height);
    hit.welcome_panel = Some(rect);
    canvas.shadow(
        x as f32 + 2.0,
        y as f32 + 6.0,
        width as f32,
        height as f32,
        (14.0 * s).max(4.0),
        (20.0 * s).max(6.0),
        palette.shadow,
    );
    controls::panel(
        canvas,
        rect,
        palette.popup_bg,
        palette.focus_ring,
        (10.0 * s).max(4.0),
    );
    let pad = (16.0 * s).round().max(8.0) as i32;
    let title_y = rect.y + pad + (10.0 * s) as i32;
    controls::label_weighted(
        canvas,
        &mut fonts.title,
        &view.title,
        rect.x + pad,
        title_y,
        palette.tab_active_fg,
        width.saturating_sub((pad as u32) * 2 + 32),
        TextWeight::Strong,
    );
    let close = Rect::new(rect.right() - pad - 24, title_y - 12, 24, 24);
    icons::close(canvas, close, palette.muted, s);
    hit.welcome_close = Some(close);
    controls::label(
        canvas,
        &mut fonts.small,
        &view.subtitle,
        rect.x + pad,
        title_y + (16.0 * s) as i32,
        palette.muted,
        width.saturating_sub((pad as u32) * 2),
    );
    let body_top = title_y + (34.0 * s) as i32;
    let hint_y = rect.bottom() - pad - (8.0 * s) as i32;
    let column_gap = (18.0 * s) as u32;
    let inner_w = width.saturating_sub((pad as u32) * 2);
    let left_w = (inner_w as f32 * 0.56) as u32;
    let right_x = rect.x + pad + left_w as i32 + column_gap as i32;
    let right_w = inner_w.saturating_sub(left_w + column_gap);
    paint_left(
        canvas, hit, view, rect, pad, left_w, body_top, hint_y, palette, fonts, s,
    );
    paint_right(
        canvas, view, right_x, right_w, body_top, hint_y, palette, fonts, s,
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
