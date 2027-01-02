// SPDX-License-Identifier: GPL-3.0-or-later

//! Live theme preview card: mini chrome mockup and inline contrast status.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::ThemeView;
use crate::ui::palette::Palette;

use super::preview_mock;
use crate::ui::paint::controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &ThemeView,
    rect: Rect,
    pad: i32,
    inner_w: u32,
    y: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) -> i32 {
    let height = (112.0 * scale).round().max(88.0) as u32;
    let card = Rect::new(rect.x + pad, y, inner_w, height);
    controls::panel(
        canvas,
        card,
        palette.background,
        palette.border,
        (8.0 * scale).max(4.0),
    );
    let mock_w = (inner_w as f32 * 0.56) as u32;
    preview_mock::paint(canvas, card, mock_w, height, palette, scale);
    let lines_x = card.x + mock_w as i32 + 12;
    let line_w = (card.right() - lines_x - 10).max(1) as u32;
    let mut line_y = card.y + (12.0 * scale) as i32;
    for (label, _ratio, ok) in &view.contrast {
        let color = if *ok { palette.success } else { palette.danger };
        controls::label(
            canvas,
            &mut fonts.small,
            label,
            lines_x,
            line_y,
            color,
            line_w,
        );
        line_y += (12.0 * scale) as i32;
    }
    let summary = format!("{}  ·  {}", view.selected.label(), view.tokens.len());
    controls::label(
        canvas,
        &mut fonts.small,
        &summary,
        lines_x,
        line_y,
        palette.muted,
        line_w,
    );
    super::preview_colors::paint(canvas, hit, view, card, palette, scale);
    y + height as i32 + (6.0 * scale) as i32
}
