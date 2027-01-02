// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke report data and canvas alpha coverage counting.

use window::ui::Canvas;

/// Evidence gathered from a painted smoke frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmokeReport {
    /// Number of painted workspaces.
    pub workspaces: usize,
    /// Number of painted terminal tabs.
    pub tabs: usize,
    /// Number of painted panes.
    pub panes: usize,
    /// Non-transparent sidebar pixels.
    pub sidebar_pixels: usize,
    /// Non-transparent workspace bar pixels.
    pub tab_pixels: usize,
    /// Non-transparent terminal tab strip pixels.
    pub terminal_tab_pixels: usize,
    /// Non-transparent divider pixels.
    pub divider_pixels: usize,
    /// Panes with rendered terminal surfaces.
    pub surfaces: usize,
    /// Painted sidebar workspace rows.
    pub sidebar_workspaces: usize,
    /// Painted sidebar terminal rows.
    pub sidebar_terminals: usize,
    /// Painted drag/drop target overlay pixels.
    pub drop_pixels: usize,
    /// Painted text overlay (selection/search) pixels inside panes.
    pub text_pixels: usize,
    /// Painted quick-open palette row pixels.
    pub palette_pixels: usize,
    /// Painted files panel row pixels.
    pub files_pixels: usize,
    /// Painted settings panel row pixels.
    pub settings_pixels: usize,
    /// Painted focus ring pixels.
    pub focus_pixels: usize,
    /// Painted tooltip pixels.
    pub tooltip_pixels: usize,
    /// Painted welcome overlay row pixels.
    pub welcome_pixels: usize,
    /// Painted layout manager row pixels.
    pub layouts_pixels: usize,
}

/// Counts non-transparent pixels inside a rectangle.
#[must_use]
pub fn count_alpha(canvas: &Canvas, rect: crate::geometry::Rect) -> usize {
    if rect.is_empty() {
        return 0;
    }
    let width = canvas.width() as i32;
    let height = canvas.height() as i32;
    let x0 = rect.x.max(0);
    let y0 = rect.y.max(0);
    let x1 = rect.right().min(width);
    let y1 = rect.bottom().min(height);
    if x0 >= x1 || y0 >= y1 {
        return 0;
    }
    let rgba = canvas.rgba();
    let mut count = 0usize;
    for y in y0..y1 {
        for x in x0..x1 {
            let index = ((y as usize * canvas.width() as usize) + x as usize) * 4;
            if rgba.get(index + 3).copied().unwrap_or(0) > 0 {
                count += 1;
            }
        }
    }
    count
}
