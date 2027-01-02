// SPDX-License-Identifier: GPL-3.0-or-later

//! Editor-style read-only preview island: header, colored lines and actions.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeModel, FilesView};
use crate::ui::palette::Palette;

use super::super::controls;
use super::preview_actions;
use super::{preview_header, preview_lines};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &FilesView,
    rect: Rect,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
    _model: &ChromeModel,
) {
    let pad = (12.0 * s).round().max(6.0) as i32;
    let Some(preview) = &view.preview else {
        controls::label(
            canvas,
            &mut fonts.small,
            &view.title,
            rect.x + pad,
            rect.y + pad + (10.0 * s) as i32,
            palette.muted,
            rect.width.saturating_sub((pad as u32) * 2),
        );
        controls::label(
            canvas,
            &mut fonts.body,
            &view.no_preview,
            rect.x + pad,
            rect.y + rect.height as i32 / 2,
            palette.muted,
            rect.width.saturating_sub((pad as u32) * 2),
        );
        return;
    };
    preview_header::paint(canvas, preview, rect, pad, palette, fonts, s);
    let actions_h = if view.can_actions {
        (28.0 * s).round().max(24.0) as i32
    } else {
        0
    };
    let content = Rect::new(
        rect.x + pad,
        rect.y + (46.0 * s) as i32,
        rect.width.saturating_sub((pad as u32) * 2),
        (rect.height as i32 - (46.0 * s) as i32 - actions_h - pad).max(1) as u32,
    );
    preview_lines::paint(canvas, preview, content, palette, fonts, s);
    if let Some(note) = &preview.note {
        controls::label(
            canvas,
            &mut fonts.small,
            note,
            rect.x + pad,
            rect.bottom() - actions_h - pad / 2,
            palette.warning,
            rect.width.saturating_sub((pad as u32) * 2),
        );
    }
    if view.can_actions {
        preview_actions::paint(
            canvas,
            hit,
            view,
            Rect::new(
                rect.x + pad / 2,
                rect.y,
                rect.width - pad as u32,
                rect.height,
            ),
            (24.0 * s).round().max(24.0) as u32,
            palette,
            fonts,
            s,
        );
    }
}
