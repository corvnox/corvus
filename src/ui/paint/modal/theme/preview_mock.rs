// SPDX-License-Identifier: GPL-3.0-or-later

//! Mini chrome mockup drawn inside the live theme preview card.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::palette::Palette;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    card: Rect,
    mock_w: u32,
    height: u32,
    palette: &Palette,
    scale: f32,
) {
    let mock = Rect::new(
        card.x + 8,
        card.y + 8,
        mock_w.saturating_sub(16),
        height.saturating_sub(16),
    );
    let sidebar_w = (mock.width as f32 * 0.24) as u32;
    canvas.fill_rect(
        mock.x,
        mock.y,
        sidebar_w as i32,
        mock.height as i32,
        palette.sidebar_bg,
    );
    let content_x = mock.x + sidebar_w as i32;
    let content_w = mock.width - sidebar_w;
    canvas.fill_rect(
        content_x,
        mock.y,
        content_w as i32,
        (10.0 * scale) as i32,
        palette.workspace_bar_bg,
    );
    canvas.fill_rect(
        content_x,
        mock.y + (10.0 * scale) as i32,
        content_w as i32,
        (8.0 * scale) as i32,
        palette.terminal_strip_bg,
    );
    let underline_w = (16.0 * scale) as i32;
    canvas.fill_rect(
        content_x + 4,
        mock.y + (10.0 * scale) as i32 - 2,
        underline_w,
        2,
        palette.indicator,
    );
    canvas.fill_rect(
        content_x + content_w as i32 / 2,
        mock.y + (18.0 * scale) as i32,
        1,
        mock.height as i32 - (18.0 * scale) as i32,
        palette.border,
    );
    canvas.fill_rect(
        content_x + 6,
        mock.y + (26.0 * scale) as i32,
        content_w as i32 / 2 - 12,
        3,
        palette.fg,
    );
    canvas.fill_rect(
        content_x + 6,
        mock.y + (34.0 * scale) as i32,
        content_w as i32 / 3,
        3,
        palette.muted,
    );
    canvas.fill_rect(
        content_x + 4 + content_w as i32 / 2,
        mock.y + (26.0 * scale) as i32,
        3,
        3,
        palette.accent,
    );
}
