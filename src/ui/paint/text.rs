// SPDX-License-Identifier: GPL-3.0-or-later

//! Painting selection, search highlights, copy cursor and pane scrollbars.

use window::ui::Canvas;

use crate::ui::fonts::UiFonts;
use crate::ui::model::{ChromeModel, TextOverlay};
use crate::ui::palette::Palette;

use super::text_search;

/// Paints terminal text overlays using Corvus tokens.
pub(crate) fn paint(
    canvas: &mut Canvas,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let overlay = &model.text;
    paint_fills(canvas, overlay, palette);
    if let Some(cursor) = overlay.copy_cursor {
        paint_copy_cursor(canvas, cursor, palette);
    }
    for bar in &overlay.scrollbars {
        bar.geometry
            .paint(canvas, palette.background, palette.focus, bar.dragging);
    }
    if let Some(bar) = &overlay.search_bar {
        text_search::paint_search(canvas, bar, model, palette, fonts);
    }
    if let Some(pane) = overlay.copy_pane {
        super::text_copy_mode::paint(canvas, pane, model, palette, fonts);
    }
}

fn paint_fills(canvas: &mut Canvas, overlay: &TextOverlay, palette: &Palette) {
    for rect in &overlay.selection {
        fill(canvas, *rect, palette.selection_bg.with_alpha(150));
    }
    for rect in &overlay.search_matches {
        fill(canvas, *rect, palette.warning.with_alpha(96));
    }
    for rect in &overlay.search_active {
        fill(canvas, *rect, palette.accent.with_alpha(168));
    }
}

fn fill(canvas: &mut Canvas, rect: crate::geometry::Rect, color: window::ui::Color) {
    canvas.fill_rect(rect.x, rect.y, rect.width as i32, rect.height as i32, color);
}

fn paint_copy_cursor(canvas: &mut Canvas, cursor: crate::geometry::Rect, palette: &Palette) {
    fill(canvas, cursor, palette.accent.with_alpha(90));
    canvas.rounded_rect_stroke(
        cursor.x as f32,
        cursor.y as f32,
        cursor.width as f32,
        cursor.height as f32,
        2.0,
        1.5,
        palette.accent,
    );
}
