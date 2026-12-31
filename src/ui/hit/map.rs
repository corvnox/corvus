// SPDX-License-Identifier: GPL-3.0-or-later

//! Hit regions recorded while painting a frame.

use crate::geometry::Rect;
use crate::model::ids::PaneId;
use crate::model::sidebar::{SidebarItem, SidebarSection};

use super::types::{DividerHit, ModalHit, TabHit};

/// Regions recorded while painting a frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HitMap {
    /// Tab strip slots in order.
    pub tabs: Vec<TabHit>,
    /// New tab button.
    pub new_tab: Option<Rect>,
    /// Sidebar collapse/expand button.
    pub sidebar_toggle: Option<Rect>,
    /// Manage SSH button.
    pub manage_ssh: Option<Rect>,
    /// Sidebar search field.
    pub search: Option<Rect>,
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
    /// Palette result rows in index order.
    pub palette_rows: Vec<Rect>,
    /// Open context menu rows in item order.
    pub context_rows: Vec<Rect>,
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
    }

    /// Finds a context menu item index at `(x, y)`.
    #[must_use]
    pub fn context_at(&self, x: i32, y: i32) -> Option<usize> {
        self.context_rows
            .iter()
            .position(|rect| rect.contains(x, y))
    }
}
