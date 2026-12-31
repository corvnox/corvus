// SPDX-License-Identifier: GPL-3.0-or-later

//! Top workspace bar frame, slots and corner controls.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::layout::Regions;
use crate::ui::model::{ChromeButton, ChromeModel};
use crate::ui::palette::Palette;

use super::{buttons, metrics, slot, ssh_button};

/// Paints the workspace bar and records workspace/button hit regions.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    regions: &Regions,
    fonts: &mut UiFonts,
) {
    let bar = regions.tab_bar;
    if bar.is_empty() {
        return;
    }
    let s = model.scale;
    super::super::surface::fill(canvas, bar, palette.workspace_bar_bg, palette);
    canvas.fill_rect(bar.x, bar.bottom() - 1, bar.width as i32, 1, palette.border);
    let pad = (8.0 * s).round().max(4.0) as i32;
    let btn = bar.height.saturating_sub((14.0 * s) as u32);
    let toggle = Rect::new(bar.x + pad, bar.y + (bar.height - btn) as i32 / 2, btn, btn);
    let toggle_hover = model.hover.button == Some(ChromeButton::SidebarToggle);
    buttons::paint_toggle(canvas, palette, toggle, s, toggle_hover);
    hit.sidebar_toggle = Some(toggle);
    let ssh_hover = model.hover.button == Some(ChromeButton::ManageSsh);
    let manage = ssh_button::paint_ssh(canvas, hit, bar, pad, btn, palette, fonts, s, ssh_hover);
    let mut x = toggle.right() + pad;
    let limit = manage.x - pad;
    let close_size = (14.0 * s).round().max(10.0) as u32;
    let mut last_right = x;
    for item in &model.workspaces.items {
        let width = metrics::slot_width(&mut fonts.title, item, s);
        if x + width as i32 > limit {
            break;
        }
        let rect = Rect::new(x, bar.y, width, bar.height);
        let hovered = model.hover.workspace == Some(item.workspace) && !item.active;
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
        );
        hit.workspaces.push(slot_hit);
        x += width as i32;
        last_right = x;
    }
    let plus = Rect::new(
        last_right + pad / 2,
        bar.y + (bar.height - btn) as i32 / 2,
        btn,
        btn,
    );
    if plus.right() <= limit {
        let plus_hover = model.hover.button == Some(ChromeButton::NewWorkspace);
        buttons::paint_plus(canvas, palette, plus, s, plus_hover);
        hit.new_workspace = Some(plus);
    }
}
