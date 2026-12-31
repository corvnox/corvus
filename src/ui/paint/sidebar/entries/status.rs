// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar row status, session kind and pin vector icons.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::pane::PaneStatus;
use crate::ui::icons;
use crate::ui::palette::Palette;

pub(super) fn status_mark(
    canvas: &mut Canvas,
    cx: f32,
    cy: f32,
    status: PaneStatus,
    palette: &Palette,
    s: f32,
) {
    let size = (12.0 * s).round().max(9.0) as u32;
    let rect = Rect::new(
        (cx - size as f32 / 2.0) as i32,
        (cy - size as f32 / 2.0) as i32,
        size,
        size,
    );
    icons::status_shape(canvas, rect, status, palette, s);
}

pub(super) fn kind_mark(
    canvas: &mut Canvas,
    cx: f32,
    cy: f32,
    kind: &str,
    palette: &Palette,
    s: f32,
) {
    let size = (15.0 * s).round().max(11.0) as u32;
    let rect = Rect::new(
        (cx - size as f32 / 2.0) as i32,
        (cy - size as f32 / 2.0) as i32,
        size,
        size,
    );
    if kind == "ssh" {
        icons::terminal_ssh(canvas, rect, palette.warning, s);
    } else {
        icons::terminal_local(canvas, rect, palette.accent, s);
    }
}

pub(super) fn pin(canvas: &mut Canvas, cx: f32, cy: f32, palette: &Palette, s: f32) {
    let size = (12.0 * s).round().max(9.0) as u32;
    let rect = Rect::new(
        (cx - size as f32 / 2.0) as i32,
        (cy - size as f32 / 2.0) as i32,
        size,
        size,
    );
    icons::pin(canvas, rect, palette.accent, s);
}
