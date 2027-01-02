// SPDX-License-Identifier: GPL-3.0-or-later

//! Window region layout shared by painting and hit testing.

use crate::config::UiConfig;
use crate::geometry::Rect;

/// Top-level chrome regions in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Regions {
    /// Top workspace tab bar (full width).
    pub tab_bar: Rect,
    /// Secondary terminal tab strip over the pane area.
    pub terminal_tabs: Rect,
    /// Sidebar (empty width when hidden).
    pub sidebar: Rect,
    /// Pane area right of the sidebar below both tab strips.
    pub panes: Rect,
    /// Bottom status bar.
    pub status: Rect,
}

/// Computes scaled chrome regions for the window and config.
#[must_use]
pub fn compute_regions(
    width: u32,
    height: u32,
    scale: f32,
    ui: &UiConfig,
    sidebar: bool,
) -> Regions {
    let s = |logical: u32| -> u32 { ((logical as f32) * scale).round().max(1.0) as u32 };
    let workspace_h = s(ui.tab_bar_height).min(height);
    let terminal_h = s(ui.terminal_tab_height).min(height.saturating_sub(workspace_h));
    let status_h = s(22).min(height.saturating_sub(workspace_h + terminal_h));
    let sidebar_body_h = height.saturating_sub(workspace_h).saturating_sub(status_h);
    let panes_h = sidebar_body_h.saturating_sub(terminal_h);
    let side_w = if sidebar {
        s(ui.sidebar_width).min(width.saturating_sub(1))
    } else {
        0
    };
    let content_w = width.saturating_sub(side_w);
    Regions {
        tab_bar: Rect::new(0, 0, width, workspace_h),
        terminal_tabs: Rect::new(side_w as i32, workspace_h as i32, content_w, terminal_h),
        sidebar: Rect::new(0, workspace_h as i32, side_w, sidebar_body_h),
        panes: Rect::new(
            side_w as i32,
            (workspace_h + terminal_h) as i32,
            content_w,
            panes_h,
        ),
        status: Rect::new(0, (height.saturating_sub(status_h)) as i32, width, status_h),
    }
}

/// Computes a centered modal rectangle clamped inside the window.
#[must_use]
pub fn centered_modal(width: u32, height: u32, box_width: u32, box_height: u32) -> Rect {
    let w = box_width.min(width.saturating_sub(32)).max(1);
    let h = box_height.min(height.saturating_sub(32)).max(1);
    let x = (width.saturating_sub(w) / 2) as i32;
    let y = (height.saturating_sub(h) / 2) as i32;
    Rect::new(x, y, w, h)
}

/// Regions with all chrome hidden (zen mode): panes fill the whole window.
#[must_use]
pub fn zen_regions(width: u32, height: u32) -> Regions {
    Regions {
        tab_bar: Rect::new(0, 0, width, 0),
        terminal_tabs: Rect::new(0, 0, 0, 0),
        sidebar: Rect::new(0, 0, 0, 0),
        panes: Rect::new(0, 0, width, height),
        status: Rect::new(0, height as i32, width, 0),
    }
}
