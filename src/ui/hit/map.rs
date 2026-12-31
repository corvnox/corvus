// SPDX-License-Identifier: GPL-3.0-or-later

//! Hit regions recorded while painting a frame.

use crate::geometry::Rect;
use crate::model::ids::PaneId;
use crate::model::sidebar::{SidebarItem, SidebarSection};

use super::types::{DividerHit, ModalHit, TabHit, WorkspaceHit};

/// Regions recorded while painting a frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HitMap {
    /// Top workspace bar slots in order.
    pub workspaces: Vec<WorkspaceHit>,
    /// Terminal tab strip slots in order.
    pub tabs: Vec<TabHit>,
    /// New workspace button.
    pub new_workspace: Option<Rect>,
    /// New tab button.
    pub new_tab: Option<Rect>,
    /// Sidebar collapse/expand button.
    pub sidebar_toggle: Option<Rect>,
    /// Manage SSH button.
    pub manage_ssh: Option<Rect>,
    /// Sidebar search field.
    pub search: Option<Rect>,
    /// Sidebar right border resize handle.
    pub sidebar_resize: Option<Rect>,
    /// Sidebar quick action: new workspace.
    pub sidebar_new_workspace: Option<Rect>,
    /// Sidebar quick action: new terminal.
    pub sidebar_new_terminal: Option<Rect>,
    /// Sidebar quick action: collapse/expand all workspaces.
    pub sidebar_toggle_all: Option<Rect>,
    /// Section headers.
    pub section_headers: Vec<(Rect, SidebarSection)>,
    /// Sidebar item rows.
    pub sidebar_items: Vec<(Rect, SidebarItem)>,
    /// Pane rectangles for focus/context.
    pub panes: Vec<(Rect, PaneId)>,
    /// Divider drag regions.
    pub dividers: Vec<DividerHit>,
    /// Modal control hits.
    pub modal: Vec<(Rect, ModalHit)>,
    /// Palette result rows in visible order.
    pub palette_rows: Vec<Rect>,
    /// First visible palette row index when scrolled.
    pub palette_offset: usize,
    /// Open context menu visible rows in item order.
    pub context_rows: Vec<Rect>,
    /// First visible context menu item index.
    pub context_offset: usize,
    /// Sidebar maximum vertical scroll in physical pixels.
    pub sidebar_scroll_max: i32,
    /// Workspace bar maximum horizontal scroll in physical pixels.
    pub workspace_scroll_max: i32,
    /// Applied workspace bar horizontal scroll.
    pub workspace_scroll: i32,
    /// Terminal tab strip maximum horizontal scroll in physical pixels.
    pub tab_scroll_max: i32,
    /// Applied terminal tab strip horizontal scroll.
    pub tab_scroll: i32,
}

impl HitMap {
    /// Finds a modal control at `(x, y)`.
    #[must_use]
    pub fn modal_at(&self, x: i32, y: i32) -> Option<&ModalHit> {
        self.modal
            .iter()
            .find(|(rect, _)| rect.contains(x, y))
            .map(|(_, hit)| hit)
    }

    /// Finds a palette row index at `(x, y)`.
    #[must_use]
    pub fn palette_at(&self, x: i32, y: i32) -> Option<usize> {
        self.palette_rows
            .iter()
            .position(|rect| rect.contains(x, y))
            .map(|index| index + self.palette_offset)
    }

    /// Finds a context menu item index at `(x, y)`.
    #[must_use]
    pub fn context_at(&self, x: i32, y: i32) -> Option<usize> {
        self.context_rows
            .iter()
            .position(|rect| rect.contains(x, y))
            .map(|index| index + self.context_offset)
    }
}
