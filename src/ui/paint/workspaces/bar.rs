// SPDX-License-Identifier: GPL-3.0-or-later

//! Top workspace bar frame and corner controls.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::layout::Regions;
use crate::ui::model::{ChromeButton, ChromeModel};
use crate::ui::palette::Palette;

use super::{bar_slots, buttons, ssh_button, toolbar};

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
    canvas.fill_rect(
        bar.x,
        bar.bottom() - 1,
        bar.width as i32,
        1,
        palette.border.mix(palette.background, 45),
    );
    let pad = (8.0 * s).round().max(4.0) as i32;
    let btn = bar
        .height
        .saturating_sub((14.0 * s) as u32)
        .max((24.0 * s).round() as u32);
    let toggle = Rect::new(bar.x + pad, bar.y + (bar.height - btn) as i32 / 2, btn, btn);
    let toggle_hover = model.hover.button == Some(ChromeButton::SidebarToggle);
    let toggle_pressed = model.hover.pressed_button == Some(ChromeButton::SidebarToggle);
    buttons::paint_toggle(canvas, palette, toggle, s, toggle_hover, toggle_pressed);
    hit.sidebar_toggle = Some(toggle);
    let ssh_hover = model.hover.button == Some(ChromeButton::ManageSsh);
    let ssh_pressed = model.hover.pressed_button == Some(ChromeButton::ManageSsh);
    let manage = ssh_button::paint_ssh(
        canvas,
        hit,
        bar,
        pad,
        btn,
        model,
        palette,
        fonts,
        s,
        ssh_hover,
        ssh_pressed,
    );
    let plus = Rect::new(
        manage.x - pad - btn as i32,
        bar.y + (bar.height - btn) as i32 / 2,
        btn,
        btn,
    );
    let plus_hover = model.hover.button == Some(ChromeButton::NewWorkspace);
    let plus_pressed = model.hover.pressed_button == Some(ChromeButton::NewWorkspace);
    let mut left = plus.x;
    if plus.x >= toggle.right() + pad {
        buttons::paint_plus(canvas, palette, plus, s, plus_hover, plus_pressed);
        hit.new_workspace = Some(plus);
        left = toolbar::paint(
            canvas,
            hit,
            model,
            palette,
            fonts,
            bar,
            btn,
            plus.x - pad,
            s,
        );
    }
    let start = toggle.right() + pad;
    let end = left - pad / 2;
    bar_slots::paint(canvas, hit, model, palette, fonts, bar, start, end);
}
