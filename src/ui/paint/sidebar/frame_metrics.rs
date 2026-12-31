// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar content height estimate and thin scrollbar painting.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::sidebar::SidebarSection;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::entries::section_count;

pub(super) fn content_height(model: &ChromeModel, row_h: u32, header_h: i32, gap: i32) -> i32 {
    let mut height = 0i32;
    for section in SidebarSection::ALL {
        height += header_h;
        if !model.sidebar.model.is_expanded(section) {
            continue;
        }
        let count = match section {
            SidebarSection::Workspaces => model.sidebar.rows.len(),
            SidebarSection::Ssh if !model.sidebar.ssh_visible => 1,
            _ => {
                section_count(section, model).max(if model.sidebar.model.query.trim().is_empty() {
                    1
                } else {
                    0
                })
            }
        };
        height += count as i32 * row_h as i32 + gap;
    }
    height
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_scrollbar(
    canvas: &mut Canvas,
    palette: &Palette,
    area: Rect,
    top: i32,
    bottom: i32,
    max: i32,
    scroll: i32,
    content: i32,
) {
    if max <= 0 || content <= 0 {
        return;
    }
    let x = area.right() - 3;
    let track = Rect::new(x, top, 2, (bottom - top).max(1) as u32);
    canvas.fill_rect(track.x, track.y, 2, track.height as i32, palette.border);
    let viewport = (bottom - top).max(1);
    let thumb_h = ((viewport as f32 * viewport as f32) / content as f32)
        .round()
        .max(12.0) as i32;
    let thumb_y = top + ((viewport - thumb_h) as f32 * (scroll as f32 / max as f32)) as i32;
    canvas.fill_rect(x, thumb_y, 2, thumb_h, palette.accent);
}
