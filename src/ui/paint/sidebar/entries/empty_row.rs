// SPDX-License-Identifier: GPL-3.0-or-later

//! Empty-workspace action row painting.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::model::ids::WorkspaceId;
use crate::model::sidebar::SidebarItem;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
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
    if hovered {
        controls::panel(
            canvas,
            rect,
            palette.sidebar_row_hover,
            Color::TRANSPARENT,
            (6.0 * s).max(3.0),
        );
    }
    let center = rect.y + (rect.height / 2) as i32;
    controls::label(
        canvas,
        &mut fonts.small,
        "+ Nueva terminal",
        rect.x + (10.0 * s).round().max(6.0) as i32,
        center,
        if hovered { palette.fg } else { palette.muted },
        rect.width.saturating_sub(20),
    );
    hit.sidebar_items.push((rect, item.clone()));
    let focused =
        model.sidebar.model.keyboard_focused && model.sidebar.model.focus.as_ref() == Some(&item);
    if focused {
        markers::focus(canvas, rect, palette, s);
    }
}
