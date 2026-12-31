// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace parent row painting: chevron, accent, count, attention and progress.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::sidebar::SidebarItem;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeModel, SidebarWorkspaceRow};
use crate::ui::palette::Palette;

use super::super::super::controls;
use super::super::chevron;
use super::{markers, row_base};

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
    let bg = row_base::setup(canvas, palette, rect, data.active, hovered, accent, s);
    let chev = Rect::new(rect.x, rect.y, (20.0 * s).max(16.0) as u32, rect.height);
    let chev_color = if data.active {
        palette.fg
    } else {
        palette.muted
    };
    chevron::paint(canvas, chev, chev_color, data.expanded, s);
    hit.sidebar_items
        .push((chev, SidebarItem::WorkspaceToggle(data.workspace)));
    let center = rect.y + (rect.height / 2) as i32;
    let dot_x = rect.x as f32 + (22.0 * s).max(16.0);
    canvas.circle(dot_x, center as f32, (2.8 * s).max(1.6), accent);
    let count = if data.panes > data.terminals {
        format!("{}·{}", data.terminals, data.panes)
    } else {
        data.terminals.to_string()
    };
    let count_w = fonts.small.measure(&count);
    let count_x = rect.right() - (8.0 * s).round().max(4.0) as i32 - count_w as i32;
    controls::label(
        canvas,
        &mut fonts.small,
        &count,
        count_x,
        center,
        palette.muted,
        count_w + 4,
    );
    let mut mark_x = count_x as f32 - (8.0 * s).max(4.0);
    if data.attention {
        markers::attention(canvas, mark_x, center as f32, palette, bg, s);
        mark_x -= (10.0 * s).max(6.0);
    }
    let title_x = (dot_x + 8.0 * s) as i32;
    let max_w = (mark_x - title_x as f32 - 2.0).max(0.0) as u32;
    let color = if data.active {
        palette.tab_active_fg
    } else {
        palette.fg
    };
    let title = controls::fit_text(&mut fonts.body, &data.title, max_w);
    controls::label(
        canvas,
        &mut fonts.body,
        &title,
        title_x,
        center,
        color,
        max_w,
    );
    if let Some(value) = data.progress {
        markers::progress(canvas, rect, value, palette, s);
    }
    row_base::finish(canvas, hit, model, palette, rect, item, s);
}
