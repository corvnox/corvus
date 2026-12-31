// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared modal header close icon button (>=24x24 target).

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::icons;
use crate::ui::palette::Palette;

/// Paints a 24px close button and records its hit region.
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    rect: Rect,
    palette: &Palette,
    scale: f32,
) {
    super::super::controls::panel(canvas, rect, palette.control_bg(), palette.border, 5.0);
    icons::close(canvas, rect, palette.fg, scale);
    hit.modal.push((rect, ModalHit::Close));
}
