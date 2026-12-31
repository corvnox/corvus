// SPDX-License-Identifier: GPL-3.0-or-later

//! Empty-workspace action row painting.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::i18n::{keys, text};
use crate::model::ids::WorkspaceId;
use crate::model::sidebar::SidebarItem;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::icons;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::super::super::controls;
use super::markers;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_empty(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    rect: Rect,
    workspace: WorkspaceId,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let item = SidebarItem::WorkspaceNewTerminal(workspace);
    let hovered = model.sidebar.hover.as_ref() == Some(&item);
    let pressed = model.sidebar.pressed.as_ref() == Some(&item);
    if hovered || pressed {
        controls::panel(
            canvas,
            rect,
            if pressed {
                palette.pressed_overlay
            } else {
                palette.sidebar_row_hover
            },
            Color::TRANSPARENT,
            (6.0 * s).max(3.0),
        );
    }
    let center = rect.y + (rect.height / 2) as i32;
    let icon_rect = Rect::new(
        rect.x + (8.0 * s) as i32,
        rect.y,
        (16.0 * s) as u32,
        rect.height,
    );
    icons::plus(
        canvas,
        icon_rect,
        if hovered { palette.fg } else { palette.muted },
        s,
    );
    controls::label(
        canvas,
        &mut fonts.small,
        text(model.lang, keys::common::SIDEBAR_NEW_TERMINAL),
        rect.x + (26.0 * s).round().max(16.0) as i32,
        center,
        if hovered { palette.fg } else { palette.muted },
        rect.width.saturating_sub((34.0 * s) as u32),
    );
    hit.sidebar_items.push((rect, item.clone()));
    let focused =
        model.sidebar.model.keyboard_focused && model.sidebar.model.focus.as_ref() == Some(&item);
    if focused {
        markers::focus(canvas, rect, palette, s);
    }
}
