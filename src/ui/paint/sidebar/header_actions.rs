// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace section header quick actions: collapse all, new terminal, new workspace.

use window::ui::Canvas;

use super::header_icons;
use crate::geometry::Rect;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeButton, ChromeModel};
use crate::ui::palette::Palette;

pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    rect: Rect,
    scale: f32,
) {
    let size = (24.0 * scale).round().max(24.0) as u32;
    let gap = (2.0 * scale).round().max(1.0) as i32;
    if rect.height < size {
        return;
    }
    let y = rect.y + (rect.height - size) as i32 / 2;
    let mut x = rect.right() - size as i32;
    let new_workspace = Rect::new(x, y, size, size);
    header_icons::hover_bg(
        canvas,
        palette,
        new_workspace,
        scale,
        model.hover.button == Some(ChromeButton::SidebarNewWorkspace),
        model.hover.pressed_button == Some(ChromeButton::SidebarNewWorkspace),
    );
    header_icons::paint_new_workspace(canvas, palette, new_workspace, scale);
    hit.sidebar_new_workspace = Some(new_workspace);
    x -= size as i32 + gap;
    let new_terminal = Rect::new(x, y, size, size);
    header_icons::hover_bg(
        canvas,
        palette,
        new_terminal,
        scale,
        model.hover.button == Some(ChromeButton::SidebarNewTerminal),
        model.hover.pressed_button == Some(ChromeButton::SidebarNewTerminal),
    );
    header_icons::paint_plus(canvas, new_terminal, scale, palette.fg);
    hit.sidebar_new_terminal = Some(new_terminal);
    x -= size as i32 + gap;
    let toggle_all = Rect::new(x, y, size, size);
    header_icons::hover_bg(
        canvas,
        palette,
        toggle_all,
        scale,
        model.hover.button == Some(ChromeButton::SidebarToggleAll),
        model.hover.pressed_button == Some(ChromeButton::SidebarToggleAll),
    );
    header_icons::paint_toggle_all(canvas, palette, toggle_all, scale);
    hit.sidebar_toggle_all = Some(toggle_all);
}
