// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace slot painting with overflow clipping and edge fades.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::{metrics, overflow, slot};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
    bar: Rect,
    start: i32,
    end: i32,
) {
    let s = model.scale;
    let layout = overflow::compute(
        fonts,
        &model.workspaces,
        bar,
        start,
        end,
        model.workspace_scroll,
        s,
    );
    hit.workspace_scroll = layout.scroll;
    hit.workspace_scroll_max = layout.max_scroll;
    let close_size = metrics::close_size(s);
    for (rect, index) in layout.slots {
        let Some(item) = model.workspaces.items.get(index) else {
            continue;
        };
        let hovered = model.hover.workspace == Some(item.workspace) && !item.active;
        let pressed = model.hover.pressed_workspace == Some(item.workspace) && !item.active;
        let close_hovered = model.hover.workspace_close == Some(item.workspace);
        let slot_hit = slot::paint(
            canvas,
            item,
            rect,
            palette,
            fonts,
            s,
            close_size,
            &model.theme,
            hovered,
            pressed,
            close_hovered,
            model.motion.hover,
        );
        hit.workspaces.push(slot_hit);
    }
    let color = palette.workspace_bar_bg;
    if layout.scroll > 0 {
        let fade_rect = Rect::new(start, bar.y, bar.width, bar.height);
        super::super::fade::paint(canvas, fade_rect, color, true, s);
    }
    if layout.scroll < layout.max_scroll {
        let fade_rect = Rect::new(end - (10.0 * s) as i32, bar.y, bar.width, bar.height);
        super::super::fade::paint(canvas, fade_rect, color, false, s);
    }
}
