// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings footer: save/revert/reset buttons, inline error and hint.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::SettingsView;
use crate::ui::palette::Palette;

use super::super::controls;
use super::layout::Layout;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &SettingsView,
    layout: &Layout,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) {
    controls::label(
        canvas,
        &mut fonts.small,
        &view.hint,
        layout.rect.x + layout.pad,
        layout.hint_y,
        palette.muted,
        layout.rect.width.saturating_sub((layout.pad as u32) * 2),
    );
    let mut bx = layout.rect.x + layout.pad;
    for (label, slot) in [
        (&view.save_label, 0u8),
        (&view.revert_label, 1),
        (&view.reset_label, 2),
    ] {
        let button = Rect::new(bx, layout.button_y, layout.button_w, layout.button_h);
        controls::button(
            canvas,
            &mut fonts.small,
            button,
            label,
            palette.control_bg(),
            palette.fg,
            (4.0 * scale).max(3.0),
        );
        match slot {
            0 => hit.settings_save = Some(button),
            1 => hit.settings_revert = Some(button),
            _ => hit.settings_reset = Some(button),
        }
        bx = button.right() + (8.0 * scale) as i32;
    }
    if let Some(error) = &view.error {
        controls::label(
            canvas,
            &mut fonts.small,
            error,
            layout.rect.x + layout.pad,
            layout.button_y - (10.0 * scale) as i32,
            palette.danger,
            layout.rect.width.saturating_sub((layout.pad as u32) * 2),
        );
    }
}
