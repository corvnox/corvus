// SPDX-License-Identifier: GPL-3.0-or-later

//! Painting the inline scrollback search bar and copy-mode banner.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{keys, text};
use crate::ui::fonts::UiFonts;
use crate::ui::model::{ChromeModel, SearchBarView};
use crate::ui::palette::Palette;

use super::controls;

pub(super) fn paint_search(
    canvas: &mut Canvas,
    bar: &SearchBarView,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let scale = model.scale;
    let width = ((320.0 * scale) as u32)
        .min(bar.pane.width.saturating_sub(16))
        .max(120);
    let height = (30.0 * scale).round().max(24.0) as u32;
    let x = (bar.pane.right() - width as i32 - (8.0 * scale) as i32).max(bar.pane.x);
    let y = bar.pane.y + (8.0 * scale) as i32;
    let rect = Rect::new(x, y, width, height);
    controls::panel(
        canvas,
        rect,
        palette.popup_bg,
        palette.focus_ring,
        (6.0 * scale).max(3.0),
    );
    let placeholder = text(model.lang, keys::text::SEARCH_PLACEHOLDER);
    let shown = if bar.query.is_empty() {
        placeholder
    } else {
        &bar.query
    };
    let color = if bar.query.is_empty() {
        palette.muted
    } else {
        palette.fg
    };
    controls::label(
        canvas,
        &mut fonts.body,
        shown,
        rect.x + 8,
        rect.y + height as i32 / 2,
        color,
        width.saturating_sub(16),
    );
    let mut summary = bar.status.clone();
    for (label, on) in [
        (&bar.case_label, bar.case_sensitive),
        (&bar.word_label, bar.whole_word),
    ] {
        if !summary.is_empty() {
            summary.push_str("  |  ");
        }
        summary.push_str(label);
        summary.push(if on { '+' } else { '-' });
    }
    if !summary.is_empty() {
        controls::label(
            canvas,
            &mut fonts.small,
            &summary,
            rect.x + 8,
            rect.bottom() + (6.0 * scale).max(4.0) as i32,
            palette.muted,
            width.saturating_sub(16),
        );
    }
}
