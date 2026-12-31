// SPDX-License-Identifier: GPL-3.0-or-later

//! Manage SSH button in the tab bar.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    bar: Rect,
    pad: i32,
    btn: u32,
    palette: &Palette,
    fonts: &mut UiFonts,
) -> Rect {
    let scale = bar.height as f32 / 38.0;
    let s = scale.clamp(0.5, 2.0);
    let ssh_text = "Gestionar SSH";
    let ssh_w = fonts
        .small
        .measure(ssh_text)
        .saturating_add((24.0 * s) as u32);
    let ssh_h = btn.min(bar.height);
    let manage = Rect::new(
        bar.right() - pad - ssh_w as i32,
        bar.y + (bar.height - ssh_h) as i32 / 2,
        ssh_w,
        ssh_h,
    );
    controls::button(
        canvas,
        &mut fonts.small,
        manage,
        ssh_text,
        palette.control_bg(),
        palette.fg,
        (6.0 * s).max(3.0),
    );
    hit.manage_ssh = Some(manage);
    manage
}
