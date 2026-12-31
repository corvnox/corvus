// SPDX-License-Identifier: GPL-3.0-or-later

//! Open terminal session entries.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::sidebar::{SidebarItem, matches_query};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::common::row_at;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_sessions(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    rect: Rect,
    bottom: i32,
    y: &mut i32,
    row_h: u32,
    fonts: &mut UiFonts,
) -> usize {
    let query = model.sidebar.model.query.clone();
    let mut shown = 0usize;
    for session in &model.sidebar.sessions {
        if !matches_query(&format!("{} {}", session.label, session.detail), &query) {
            continue;
        }
        let dot = Some(if session.active {
            palette.accent
        } else {
            palette.muted
        });
        if !row_at(
            canvas,
            hit,
            palette,
            fonts,
            rect,
            bottom,
            y,
            row_h,
            &session.label,
            &session.detail,
            SidebarItem::Session(session.pane),
            dot,
            session.active,
        ) {
            break;
        }
        shown += 1;
    }
    shown
}
