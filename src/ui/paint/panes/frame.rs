// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane borders, dividers and pane hit regions.

use window::ui::Canvas;

use crate::ui::fonts::UiFonts;
use crate::ui::hit::{DividerHit, HitMap};
use crate::ui::layout::Regions;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::borders::{expand_hit, paint_border};
use super::placeholder::paint_placeholder;

/// Paints pane borders/dividers and placeholder messages for non-live panes.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    _regions: &Regions,
    fonts: &mut UiFonts,
) {
    let border = (model.ui.border_width as f32 * model.scale).round() as u32;
    for divider in &model.panes.layout.dividers {
        canvas.fill_rect(
            divider.rect.x,
            divider.rect.y,
            divider.rect.width as i32,
            divider.rect.height as i32,
            palette.divider,
        );
        hit.dividers.push(DividerHit {
            rect: expand_hit(divider.rect, divider.axis, model.layout.divider_hit_px),
            split: divider.split,
            area: divider.area,
            axis: divider.axis,
        });
    }
    for slot in &model.panes.layout.slots {
        let active = model.panes.active_pane == Some(slot.pane);
        let border_color = if active {
            palette.focus
        } else {
            palette.border
        };
        paint_border(canvas, slot.rect, border, border_color);
        hit.panes.push((slot.rect, slot.pane));
        let inner = if border > 0 {
            slot.rect.inset(border)
        } else {
            slot.rect
        };
        let Some(info) = model.panes.panes.get(&slot.pane) else {
            continue;
        };
        if !info.status.is_live() || !info.has_surface {
            paint_placeholder(canvas, inner, info, active, palette, fonts);
        }
    }
}
