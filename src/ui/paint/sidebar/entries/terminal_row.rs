// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal child row painting: guide, kind/status, title, detail and badges.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::sidebar::SidebarItem;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeModel, SidebarTerminalRow};
use crate::ui::palette::Palette;

use super::{markers, row_base, status, terminal_text};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    rect: Rect,
    guide_x: i32,
    data: &SidebarTerminalRow,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let accent = row_base::accent(data.accent.as_deref(), palette);
    let item = SidebarItem::Terminal {
        workspace: data.workspace,
        tab: data.tab,
    };
    let hovered = model.sidebar.hover.as_ref() == Some(&item);
    let pressed = model.sidebar.pressed.as_ref() == Some(&item);
    let guide = palette.border.mix(palette.sidebar_bg, 55);
    canvas.fill_rect(guide_x, rect.y, 1, rect.height as i32, guide);
    let bg = row_base::setup(
        canvas,
        palette,
        rect,
        data.active,
        hovered,
        pressed,
        accent,
        s,
    );
    let pad = (7.0 * s).round().max(4.0) as i32;
    let center = rect.y + (rect.height / 2) as i32;
    let mark_x = rect.x + pad + (6.0 * s) as i32;
    status::kind_mark(canvas, mark_x as f32, center as f32, &data.kind, palette, s);
    let mut right = rect.right() - pad;
    let status_size = (14.0 * s) as i32;
    let status_x = right - status_size;
    status::status_mark(
        canvas,
        status_x as f32 + status_size as f32 / 2.0,
        center as f32,
        data.status,
        palette,
        s,
    );
    right -= (18.0 * s) as i32;
    if data.attention {
        markers::attention(canvas, right as f32 - 5.0 * s, center as f32, palette, s);
        right -= (13.0 * s) as i32;
    }
    if data.pinned {
        status::pin(canvas, right as f32 - 5.0 * s, center as f32, palette, s);
        right -= (13.0 * s) as i32;
    }
    let title_x = mark_x + (10.0 * s) as i32;
    let max_w = (right - title_x - 3).max(0) as u32;
    let editing = model
        .sidebar
        .inline_rename
        .as_ref()
        .filter(|rename| rename.tab == Some(data.tab))
        .map(|rename| rename.value.as_str());
    terminal_text::paint(
        canvas, palette, fonts, model.lang, rect, data, title_x, max_w, editing,
    );
    if let Some(value) = data.progress {
        markers::progress(canvas, rect, value, palette, s);
    }
    let _ = bg;
    row_base::finish(canvas, hit, model, palette, rect, item, s);
}
