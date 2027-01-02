// SPDX-License-Identifier: GPL-3.0-or-later

//! Hit regions recorded while painting a frame.
#![allow(missing_docs)]

use crate::geometry::Rect;
use crate::model::ids::PaneId;
use crate::model::sidebar::{SidebarItem, SidebarSection};

use super::types::{DividerHit, ModalHit, TabHit, WorkspaceHit};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HitMap {
    pub workspaces: Vec<WorkspaceHit>,
    pub tabs: Vec<TabHit>,
    pub new_workspace: Option<Rect>,
    pub new_tab: Option<Rect>,
    pub sidebar_toggle: Option<Rect>,
    pub manage_ssh: Option<Rect>,
    pub search: Option<Rect>,
    pub sidebar_resize: Option<Rect>,
    pub sidebar_new_workspace: Option<Rect>,
    pub sidebar_new_terminal: Option<Rect>,
    pub sidebar_toggle_all: Option<Rect>,
    pub quick_open_button: Option<Rect>,
    pub files_button: Option<Rect>,
    pub settings_button: Option<Rect>,
    pub welcome_button: Option<Rect>,
    pub section_headers: Vec<(Rect, SidebarSection)>,
    pub sidebar_items: Vec<(Rect, SidebarItem)>,
    pub panes: Vec<(Rect, PaneId)>,
    pub dividers: Vec<DividerHit>,
    pub modal: Vec<(Rect, ModalHit)>,
    pub palette_rows: Vec<Rect>,
    pub palette_offset: usize,
    pub context_rows: Vec<Rect>,
    pub context_offset: usize,
    pub sidebar_scroll_max: i32,
    pub workspace_scroll_max: i32,
    pub workspace_scroll: i32,
    pub tab_scroll_max: i32,
    pub tab_scroll: i32,
    pub welcome_panel: Option<Rect>,
    pub welcome_close: Option<Rect>,
    pub welcome_rows: Vec<Rect>,
    pub welcome_offset: usize,
    pub layouts_panel: Option<Rect>,
    pub layouts_close: Option<Rect>,
    pub layouts_rows: Vec<Rect>,
    pub layouts_offset: usize,
    pub layouts_edit: Option<Rect>,
    pub detached_panel: Option<Rect>,
    pub detached_close: Option<Rect>,
    pub detached_rows: Vec<Rect>,
    pub detached_offset: usize,
    pub focus_ring: Option<Rect>,
    pub tooltip: Option<Rect>,
    pub settings_panel: Option<Rect>,
    pub settings_close: Option<Rect>,
    pub settings_save: Option<Rect>,
    pub settings_revert: Option<Rect>,
    pub settings_reset: Option<Rect>,
    pub settings_tab_general: Option<Rect>,
    pub settings_tab_keys: Option<Rect>,
    pub settings_search: Option<Rect>,
    pub settings_rows: Vec<Rect>,
    pub settings_offset: usize,
    pub file_panel: Option<Rect>,
    pub file_close: Option<Rect>,
    pub file_open_system: Option<Rect>,
    pub file_insert: Option<Rect>,
    pub file_rows: Vec<Rect>,
    pub file_offset: usize,
}
