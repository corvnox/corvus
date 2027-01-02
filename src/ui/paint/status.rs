// SPDX-License-Identifier: GPL-3.0-or-later

//! Bottom status bar: active workspace/tab, cwd, panes/zoom, preset and helper.

use window::ui::Canvas;

use crate::i18n::{keys, text};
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
    let hairline = palette.border.mix(palette.background, 45);
    canvas.fill_rect(bar.x, bar.y, bar.width as i32, 1, hairline);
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
        .unwrap_or_else(|| text(model.lang, keys::chrome::STATUS_NO_WORKSPACE));
    let active_tab = model
        .tabs
        .active
        .and_then(|id| model.tabs.tabs.iter().find(|item| item.tab == id));
    let tab_title = active_tab
        .map(|item| item.title.as_str())
        .unwrap_or_else(|| text(model.lang, keys::chrome::STATUS_NO_TERMINAL));
    let mut left = crate::i18n::format(
        model.lang,
        keys::chrome::STATUS_SUMMARY,
        &[
            ("ws", &model.workspaces.items.len().to_string()),
            ("ws_title", workspace_title),
            ("tabs", &model.tabs.tabs.len().to_string()),
            ("panes", &model.tabs.pane_count.to_string()),
            ("tab_title", tab_title),
        ],
    );
    if model.panes.zoomed {
        left.push_str("  ·  ");
        left.push_str(text(model.lang, keys::chrome::STATUS_ZOOM));
    }
    if let Some(pane) = model.panes.active_pane
        && let Some(info) = model.panes.panes.get(&pane)
        && !info.detail.is_empty()
    {
        left.push_str("  ·  ");
        left.push_str(&info.detail);
    }
    let helper = model
        .sidebar
        .ssh
        .helper
        .as_deref()
        .unwrap_or_else(|| text(model.lang, keys::chrome::STATUS_SSH_FALLBACK));
    let right = format!("{}  |  {}", model.theme.preset_label(), helper);
    let right_w = fonts.small.measure(&right) as i32;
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
        (right_w + 8) as u32,
    );
}
