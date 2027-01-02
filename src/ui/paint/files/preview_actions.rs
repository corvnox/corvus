// SPDX-License-Identifier: GPL-3.0-or-later

//! Compact preview footer buttons for external open and quoted-path insert.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::FilesView;
use crate::ui::palette::Palette;

use super::super::controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &FilesView,
    rect: Rect,
    height: u32,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) {
    let gap = (8.0 * s) as u32;
    let width = (rect.width.saturating_sub(gap) / 2).min((190.0 * s) as u32 * 2);
    let total = width * 2 + gap;
    let x = rect.right() - total as i32;
    let y = rect.bottom() - height as i32;
    let open = Rect::new(x, y, width, height);
    let insert = Rect::new(open.right() + gap as i32, y, width, height);
    for (button, label) in [(&open, &view.open_label), (&insert, &view.insert_label)] {
        controls::panel(
            canvas,
            *button,
            palette.control_bg(),
            palette.border.mix(palette.background, 25),
            (6.0 * s).max(4.0),
        );
        controls::button(
            canvas,
            &mut fonts.small,
            *button,
            label,
            window::ui::Color::TRANSPARENT,
            palette.fg,
            0.0,
        );
    }
    hit.file_open_system = Some(open);
    hit.file_insert = Some(insert);
}
