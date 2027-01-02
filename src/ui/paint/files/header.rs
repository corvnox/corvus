// SPDX-License-Identifier: GPL-3.0-or-later

//! Files panel header: title, workspace breadcrumb/mode and close control.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::icons;
use crate::ui::model::{ChromeModel, FilesView};
use crate::ui::palette::Palette;

use super::super::controls::{self, TextWeight};
use super::layout::FilesLayout;

pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &FilesView,
    layout: &FilesLayout,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let rect = layout.rect;
    let center = rect.y + layout.pad + layout.header_h as i32 / 2;
    let title = match &view.mode_label {
        Some(mode) => format!("{} · {mode}", view.title),
        None => view.title.clone(),
    };
    let title_w = controls::label_weighted(
        canvas,
        &mut fonts.title,
        &title,
        rect.x + layout.pad,
        center,
        palette.tab_active_fg,
        (180.0 * s) as u32,
        TextWeight::Strong,
    );
    let crumb_x = rect.x + layout.pad + title_w as i32 + (10.0 * s) as i32;
    let close = Rect::new(rect.right() - layout.pad - 24, center - 12, 24, 24);
    let crumb_max = close.x.saturating_sub(crumb_x + 8).max(0) as u32;
    controls::label(
        canvas,
        &mut fonts.small,
        &view.root,
        crumb_x,
        center,
        palette.muted,
        crumb_max,
    );
    icons::close(canvas, close, palette.muted, s);
    hit.file_close = Some(close);
}
