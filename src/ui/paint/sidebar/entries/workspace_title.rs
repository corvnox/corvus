// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace row title or inline rename field.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::model::{ChromeModel, SidebarWorkspaceRow};
use crate::ui::palette::Palette;

use super::super::super::controls::{self, TextWeight};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    model: &ChromeModel,
    data: &SidebarWorkspaceRow,
    fonts: &mut UiFonts,
    palette: &Palette,
    rect: Rect,
    title_x: i32,
    max_w: u32,
    center: i32,
) {
    let editing = model
        .sidebar
        .inline_rename
        .as_ref()
        .filter(|rename| rename.workspace == Some(data.workspace))
        .map(|rename| rename.value.as_str());
    if let Some(value) = editing {
        let field = Rect::new(
            title_x,
            rect.y + 3,
            max_w.max(48),
            rect.height.saturating_sub(6),
        );
        controls::field(canvas, &mut fonts.body, field, value, true, "", palette);
        return;
    }
    let color = if data.active {
        palette.tab_active_fg
    } else {
        palette.fg
    };
    let weight = if data.active {
        TextWeight::Strong
    } else {
        TextWeight::Medium
    };
    controls::label_weighted(
        canvas,
        &mut fonts.body,
        &data.title,
        title_x,
        center,
        color,
        max_w,
        weight,
    );
}
