// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane islands/borders, dividers and pane hit regions.

use window::ui::Canvas;

use crate::ui::fonts::UiFonts;
use crate::ui::hit::{DividerHit, HitMap};
use crate::ui::layout::Regions;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::borders::expand_hit;
use super::divider::paint_one;
use super::island_divider;
use super::pane_frame::{paint_pane_frame, slip_inner};
use super::placeholder::paint_placeholder;

/// Paints pane islands/borders/dividers and placeholder messages.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    _regions: &Regions,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let border = (model.ui.border_width as f32 * s).round() as u32;
    let islands = model.ui.pane_islands;
    for divider in &model.panes.layout.dividers {
        if islands {
            island_divider::paint(canvas, model, palette, divider);
        } else {
            paint_one(canvas, model, palette, divider);
        }
        hit.dividers.push(DividerHit {
            rect: expand_hit(divider.rect, divider.axis, model.layout.divider_hit_px),
            split: divider.split,
            area: divider.area,
            axis: divider.axis,
        });
    }
    let radius = if islands {
        (model.ui.pane_radius as f32 * s).round().max(0.0) as u32
    } else {
        0
    };
    for slot in &model.panes.layout.slots {
        let active = model.panes.active_pane == Some(slot.pane);
        hit.panes.push((slot.rect, slot.pane));
        let inner = slip_inner(slot.rect, border, radius, islands);
        let Some(info) = model.panes.panes.get(&slot.pane) else {
            paint_pane_frame(canvas, slot.rect, border, radius, active, islands, palette);
            continue;
        };
        if !info.status.is_live() || !info.has_surface {
            paint_placeholder(canvas, inner, info, active, model, palette, fonts);
        }
        paint_pane_frame(canvas, slot.rect, border, radius, active, islands, palette);
    }
}
