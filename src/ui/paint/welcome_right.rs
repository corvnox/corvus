// SPDX-License-Identifier: GPL-3.0-or-later

//! Welcome right column: keyboard cheatsheet and SSH helper guidance.

use window::ui::Canvas;

use crate::ui::fonts::UiFonts;
use crate::ui::model::WelcomeView;
use crate::ui::palette::Palette;

use super::controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_right(
    canvas: &mut Canvas,
    view: &WelcomeView,
    x: i32,
    width: u32,
    mut y: i32,
    bottom: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) {
    controls::label(
        canvas,
        &mut fonts.small,
        &view.cheatsheet_title,
        x,
        y,
        palette.accent,
        width,
    );
    y += (14.0 * s) as i32;
    for (label, chord) in &view.cheatsheet {
        if y + (18.0 * s) as i32 > bottom {
            break;
        }
        controls::label(
            canvas,
            &mut fonts.small,
            label,
            x,
            y + (6.0 * s) as i32,
            palette.fg,
            width.saturating_sub(80),
        );
        controls::label(
            canvas,
            &mut fonts.small,
            chord,
            x + width.saturating_sub(76) as i32,
            y + (6.0 * s) as i32,
            palette.muted,
            76,
        );
        y += (18.0 * s) as i32;
    }
    if let Some(warning) = &view.ssh_missing {
        controls::label(
            canvas,
            &mut fonts.small,
            warning,
            x,
            bottom - (8.0 * s) as i32,
            palette.warning,
            width,
        );
    }
}
