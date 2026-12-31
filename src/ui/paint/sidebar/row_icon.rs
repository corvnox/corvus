// SPDX-License-Identifier: GPL-3.0-or-later

//! Leading vector icon per generic sidebar row kind.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::sidebar::SidebarItem;
use crate::ui::icons;
use crate::ui::palette::Palette;

pub(super) fn paint_icon(
    canvas: &mut Canvas,
    item: &SidebarItem,
    rect: Rect,
    palette: &Palette,
    s: f32,
) {
    match item {
        SidebarItem::Favorite(_) | SidebarItem::Recent(_) => {
            icons::folder(canvas, rect, palette.muted, s)
        }
        SidebarItem::Profile(_) => icons::profile(canvas, rect, palette.muted, s),
        SidebarItem::Ssh(_) => icons::terminal_ssh(canvas, rect, palette.warning, s),
        _ => {}
    }
}
