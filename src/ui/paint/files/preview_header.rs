// SPDX-License-Identifier: GPL-3.0-or-later

//! Preview island header: file name, parent path and metadata.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::model::FilesPreviewView;
use crate::ui::palette::Palette;

use super::super::controls::{self, TextWeight};

pub(super) fn paint(
    canvas: &mut Canvas,
    preview: &FilesPreviewView,
    rect: Rect,
    pad: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) {
    let right_reserve = (140.0 * s) as u32;
    controls::label_weighted(
        canvas,
        &mut fonts.title,
        &preview.name,
        rect.x + pad,
        rect.y + pad + (8.0 * s) as i32,
        palette.tab_active_fg,
        rect.width.saturating_sub((pad as u32) * 2 + right_reserve),
        TextWeight::Strong,
    );
    controls::label(
        canvas,
        &mut fonts.small,
        &preview.path,
        rect.x + pad,
        rect.y + pad + (24.0 * s) as i32,
        palette.muted,
        rect.width.saturating_sub((pad as u32) * 2),
    );
    let meta_w = fonts
        .small
        .measure(&preview.meta)
        .min(right_reserve.saturating_sub((8.0 * s) as u32));
    controls::label(
        canvas,
        &mut fonts.small,
        &preview.meta,
        rect.right() - pad - meta_w as i32,
        rect.y + pad + (8.0 * s) as i32,
        palette.muted,
        meta_w + 4,
    );
    canvas.fill_rect(
        rect.x + pad,
        rect.y + (42.0 * s) as i32,
        rect.width.saturating_sub((pad as u32) * 2) as i32,
        1,
        palette.border.mix(palette.background, 35),
    );
}
