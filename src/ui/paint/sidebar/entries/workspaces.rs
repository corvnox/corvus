// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace tree entry loop for the WORKSPACES sidebar section.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeModel, SidebarRowKind};
use crate::ui::palette::Palette;

use super::{empty_row, terminal_row, workspace_row};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_workspaces(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    rect: Rect,
    top: i32,
    bottom: i32,
    y: &mut i32,
    row_h: u32,
    fonts: &mut UiFonts,
) -> usize {
    let s = model.scale;
    let indent = (12.0 * s).round().max(6.0) as u32;
    let mut shown = 0usize;
    for row in &model.sidebar.rows {
        if *y + row_h as i32 <= top {
            *y += row_h as i32;
            shown += 1;
            continue;
        }
        if *y + row_h as i32 > bottom {
            break;
        }
        match &row.kind {
            SidebarRowKind::Workspace(data) => {
                let r = Rect::new(rect.x, *y, rect.width, row_h);
                workspace_row::paint(canvas, hit, model, palette, r, data, fonts);
            }
            SidebarRowKind::Terminal(data) => {
                let r = Rect::new(
                    rect.x + indent as i32,
                    *y,
                    rect.width.saturating_sub(indent),
                    row_h,
                );
                let guide_x = rect.x + (indent as i32) / 2;
                terminal_row::paint(canvas, hit, model, palette, r, guide_x, data, fonts);
            }
            SidebarRowKind::Empty { workspace } => {
                let r = Rect::new(
                    rect.x + indent as i32,
                    *y,
                    rect.width.saturating_sub(indent),
                    row_h,
                );
                empty_row::paint_empty(canvas, hit, model, palette, r, *workspace, fonts);
            }
        }
        *y += row_h as i32;
        shown += 1;
    }
    shown
}
