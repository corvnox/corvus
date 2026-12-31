// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace bar SSH manager button painting with disabled/helper state.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{keys, text};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;
use crate::ui::paint::controls;
use crate::ui::palette::Palette;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_ssh(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    bar: Rect,
    right_pad: i32,
    height: u32,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
    hovered: bool,
    pressed: bool,
) -> Rect {
    let label = text(model.lang, keys::chrome::BAR_SSH);
    let width = fonts
        .small
        .measure(label)
        .saturating_add((22.0 * s) as u32)
        .max((48.0 * s) as u32);
    let rect = Rect::new(
        bar.right() - right_pad - width as i32,
        bar.y + (bar.height - height) as i32 / 2,
        width,
        height.max((24.0 * s).round() as u32),
    );
    let available = model.sidebar.ssh_visible;
    let fill = if pressed {
        palette.pressed_overlay
    } else if hovered {
        palette.hover_overlay
    } else {
        palette.control_bg()
    };
    controls::panel(canvas, rect, fill, palette.border, (6.0 * s).max(3.0));
    let fg = if available {
        palette.fg
    } else {
        palette.disabled_fg
    };
    let text_w = fonts.small.measure(label);
    let x = rect.x + ((rect.width.saturating_sub(text_w)) / 2) as i32;
    controls::label(
        canvas,
        &mut fonts.small,
        label,
        x,
        rect.y + (rect.height / 2) as i32,
        fg,
        rect.width.saturating_sub(6),
    );
    hit.manage_ssh = Some(rect);
    rect
}
