// SPDX-License-Identifier: GPL-3.0-or-later

//! Bottom status bar showing workspace counts and helper status.

use window::ui::Canvas;

use crate::ui::fonts::UiFonts;
use crate::ui::layout::Regions;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::controls;

/// Paints the bottom status bar.
pub(crate) fn paint(
    canvas: &mut Canvas,
    model: &ChromeModel,
    palette: &Palette,
    regions: &Regions,
    fonts: &mut UiFonts,
) {
    let bar = regions.status;
    if bar.is_empty() {
        return;
    }
    super::surface::fill(canvas, bar, palette.chrome_bg, palette);
    canvas.fill_rect(bar.x, bar.y, bar.width as i32, 1, palette.border);
    let pad = (10.0 * model.scale).round().max(4.0) as i32;
    let y_center = bar.y + (bar.height / 2) as i32;
    let workspace_title = model
        .workspaces
        .active
        .and_then(|id| {
            model
                .workspaces
                .items
                .iter()
                .find(|item| item.workspace == id)
        })
        .map(|item| item.title.as_str())
        .unwrap_or("sin workspace");
    let active_title = model
        .tabs
        .active
        .and_then(|id| model.tabs.tabs.iter().find(|item| item.tab == id))
        .map(|item| item.title.as_str())
        .unwrap_or("sin terminal");
    let left = format!(
        "Corvus  |  {} workspaces  |  {}  ·  {} terminales  {} paneles  |  {}",
        model.workspaces.items.len(),
        workspace_title,
        model.tabs.tabs.len(),
        model.tabs.pane_count,
        active_title
    );
    let helper = model
        .sidebar
        .ssh
        .helper
        .as_deref()
        .unwrap_or("ssh del sistema");
    let right = format!("{}  |  {}", model.theme.preset_label(), helper);
    let right_w = font_width(&mut fonts.small, &right);
    let left_max = bar.width.saturating_sub((right_w + 40).max(0) as u32);
    controls::label(
        canvas,
        &mut fonts.small,
        &left,
        bar.x + pad,
        y_center,
        palette.muted,
        left_max.max(40),
    );
    controls::label(
        canvas,
        &mut fonts.small,
        &right,
        bar.right() - pad - right_w,
        y_center,
        palette.muted,
        right_w as u32 + 8,
    );
}

fn font_width(font: &mut window::ui::UiFont, text: &str) -> i32 {
    font.measure(text) as i32
}
