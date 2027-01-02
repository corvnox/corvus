// SPDX-License-Identifier: GPL-3.0-or-later

//! Visible 2 px focus rings for focused chrome bars.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::hit::HitMap;
use crate::ui::layout::Regions;
use crate::ui::model::ChromeModel;
use crate::ui::model::FocusArea;
use crate::ui::palette::Palette;

/// Paints a focus ring around the focused workspace bar, tab strip or sidebar.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    regions: &Regions,
) {
    let region = match model.focus_area {
        FocusArea::Workspaces => regions.tab_bar,
        FocusArea::Tabs => regions.terminal_tabs,
        FocusArea::Sidebar if !regions.sidebar.is_empty() => regions.sidebar,
        FocusArea::Pane | FocusArea::Sidebar | FocusArea::Overlay => return,
    };
    if region.width <= 4 || region.height <= 4 {
        return;
    }
    let ring = Rect::new(
        region.x + 1,
        region.y + 1,
        region.width.saturating_sub(2),
        region.height.saturating_sub(2),
    );
    canvas.rounded_rect_stroke(
        ring.x as f32,
        ring.y as f32,
        ring.width as f32,
        ring.height as f32,
        2.0,
        2.0,
        palette.focus_ring,
    );
    hit.focus_ring = Some(ring);
}
