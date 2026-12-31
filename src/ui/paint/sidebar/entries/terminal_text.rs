// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal row title and detail text painting.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::model::SidebarTerminalRow;
use crate::ui::palette::Palette;

use super::super::super::controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    palette: &Palette,
    fonts: &mut UiFonts,
    rect: Rect,
    data: &SidebarTerminalRow,
    title_x: i32,
    max_w: u32,
    editing: Option<&str>,
) {
    if let Some(value) = editing {
        let field = Rect::new(
            title_x,
            rect.y + 3,
            max_w.max(48),
            rect.height.saturating_sub(6),
        );
        controls::field(canvas, &mut fonts.body, field, value, true, "", palette);
        return;
    }
    let title_center = rect.y + (rect.height as f32 * 0.35) as i32;
    let detail_center = rect.y + (rect.height as f32 * 0.70) as i32;
    let title_color = if data.active {
        palette.tab_active_fg
    } else {
        palette.fg
    };
    let title = controls::fit_text(&mut fonts.body, &data.title, max_w);
    controls::label(
        canvas,
        &mut fonts.body,
        &title,
        title_x,
        title_center,
        title_color,
        max_w,
    );
    let detail = if data.detail.is_empty() {
        data.kind.clone()
    } else {
        format!("{} · {}", data.kind, data.detail)
    };
    controls::label(
        canvas,
        &mut fonts.small,
        &detail,
        title_x,
        detail_center,
        palette.muted,
        max_w,
    );
}
