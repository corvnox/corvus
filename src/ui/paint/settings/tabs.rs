// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings tab buttons with active surface and accent underline.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::SettingsView;
use crate::ui::palette::Palette;

use super::super::controls::{self, TextWeight};
use super::layout::Layout;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_tabs(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &SettingsView,
    start_x: i32,
    center: i32,
    layout: &Layout,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) {
    let mut x = start_x;
    for (label, active, is_general) in [
        (&view.tab_general, view.general_active, true),
        (&view.tab_keys, view.keys_active, false),
    ] {
        let text_w = fonts.body.measure(label);
        let width = text_w.saturating_add((20.0 * scale) as u32);
        let rect = Rect::new(
            x,
            center - layout.header_h as i32 / 2,
            width,
            layout.header_h,
        );
        if active {
            controls::panel(
                canvas,
                rect,
                palette.sidebar_row_selected,
                window::ui::Color::TRANSPARENT,
                (5.0 * scale).max(3.0),
            );
            canvas.fill_rect(
                rect.x + 6,
                rect.bottom() - 2,
                rect.width.saturating_sub(12) as i32,
                2,
                palette.accent,
            );
        }
        controls::label_weighted(
            canvas,
            &mut fonts.body,
            label,
            rect.x + 10,
            center,
            if active {
                palette.tab_active_fg
            } else {
                palette.muted
            },
            width.saturating_sub(16),
            if active {
                TextWeight::Strong
            } else {
                TextWeight::Regular
            },
        );
        if is_general {
            hit.settings_tab_general = Some(rect);
        } else {
            hit.settings_tab_keys = Some(rect);
        }
        x = rect.right() + (6.0 * scale) as i32;
    }
}
