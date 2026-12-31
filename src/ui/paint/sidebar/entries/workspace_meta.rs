// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace row right-side count and attention markers.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::model::SidebarWorkspaceRow;
use crate::ui::palette::Palette;

use super::super::super::controls;
use super::markers;

pub(super) fn paint(
    canvas: &mut Canvas,
    fonts: &mut UiFonts,
    palette: &Palette,
    rect: Rect,
    data: &SidebarWorkspaceRow,
    center: i32,
    s: f32,
) -> f32 {
    let count = if data.panes > data.terminals {
        format!("{}·{}", data.terminals, data.panes)
    } else {
        data.terminals.to_string()
    };
    let count_w = fonts.small.measure(&count);
    let count_x = rect.right() - (8.0 * s).round().max(4.0) as i32 - count_w as i32;
    controls::label_tabular(
        canvas,
        &mut fonts.small,
        &count,
        count_x,
        center,
        palette.muted,
        count_w + 4,
    );
    let mut mark_x = count_x as f32 - (8.0 * s).max(4.0);
    if data.attention {
        markers::attention(canvas, mark_x, center as f32, palette, s);
        mark_x -= (13.0 * s).max(9.0);
    }
    mark_x
}
