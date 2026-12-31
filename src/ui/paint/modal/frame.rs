// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal scrim and variant dispatch.

use window::ui::Canvas;

use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeModel, ModalView};
use crate::ui::palette::Palette;

use super::{confirm, prompt, ssh, theme};

/// Paints the modal scrim and the active dialog.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    modal: &ModalView,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let phase = model.motion.overlay.clamp(0.0, 1.0);
    let scrim = palette
        .scrim
        .with_alpha((palette.scrim.a as f32 * phase) as u8);
    canvas.fill_rect(0, 0, model.width as i32, model.height as i32, scrim);
    match modal {
        ModalView::Ssh(view) => ssh::paint(canvas, hit, view, model, palette, fonts),
        ModalView::Theme(view) => theme::paint(canvas, hit, view, model, palette, fonts),
        ModalView::Confirm(view) => confirm::paint(canvas, hit, view, model, palette, fonts),
        ModalView::Prompt(view) => prompt::paint(canvas, hit, view, model, palette, fonts),
    }
}
