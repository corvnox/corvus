// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace parent row: chevron, icon, count, attention, progress and rename.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::sidebar::SidebarItem;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::icons;
use crate::ui::model::{ChromeModel, SidebarWorkspaceRow};
use crate::ui::palette::Palette;

use super::super::chevron;
use super::{markers, row_base, workspace_meta, workspace_title};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    rect: Rect,
    data: &SidebarWorkspaceRow,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let accent = row_base::accent(data.accent.as_deref(), palette);
    let item = SidebarItem::Workspace(data.workspace);
    let hovered = model.sidebar.hover.as_ref() == Some(&item);
    let pressed = model.sidebar.pressed.as_ref() == Some(&item);
    let _ = row_base::setup(
        canvas,
        palette,
        rect,
        data.active,
        hovered,
        pressed,
        accent,
        s,
    );
    let chev = Rect::new(rect.x, rect.y, (20.0 * s).max(16.0) as u32, rect.height);
    let chev_color = if data.active {
        palette.fg
    } else {
        palette.muted
    };
    chevron::paint(canvas, chev, chev_color, data.chevron_phase, s);
    hit.sidebar_items
        .push((chev, SidebarItem::WorkspaceToggle(data.workspace)));
    let center = rect.y + (rect.height / 2) as i32;
    let icon_x = rect.x + (20.0 * s).round().max(16.0) as i32;
    let icon_w = (16.0 * s).round().max(12.0) as u32;
    icons::workspace(
        canvas,
        Rect::new(icon_x, rect.y, icon_w, rect.height),
        accent,
        s,
    );
    let mark_x = workspace_meta::paint(canvas, fonts, palette, rect, data, center, s);
    let title_x = icon_x + icon_w as i32 + (6.0 * s) as i32;
    let max_w = (mark_x - title_x as f32 - 2.0).max(0.0) as u32;
    workspace_title::paint(
        canvas, model, data, fonts, palette, rect, title_x, max_w, center,
    );
    if let Some(value) = data.progress {
        markers::progress(canvas, rect, value, palette, s);
    }
    row_base::finish(canvas, hit, model, palette, rect, item, s);
}
