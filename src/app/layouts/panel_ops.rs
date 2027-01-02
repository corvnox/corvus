// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout manager opening, selection and apply/save/rename starts.

use crate::app::state::CorvusApp;
use crate::i18n::keys;
use crate::state::PersistedLayout;

use super::panel_model::{LayoutsEditKind, LayoutsPanelState};

impl CorvusApp {
    /// Opens the visual layout manager overlay.
    pub fn open_layouts_panel(&mut self) {
        self.context = None;
        self.modal = None;
        self.palette = None;
        self.files = None;
        self.settings = None;
        self.welcome = None;
        self.detached = None;
        self.layouts_panel = Some(LayoutsPanelState {
            selected: 0,
            edit: None,
        });
        self.begin_overlay_motion();
        self.dirty = true;
    }

    /// Selected saved layout, if any.
    #[must_use]
    pub fn layouts_selected(&self) -> Option<PersistedLayout> {
        let state = self.layouts_panel.as_ref()?;
        let index = state.selected.min(self.layouts.len().saturating_sub(1));
        self.layouts.get(index).cloned()
    }

    /// Moves the layout selection by `delta`.
    pub fn layouts_move(&mut self, delta: i32) {
        let count = self.layouts.len();
        if count == 0 {
            return;
        }
        let Some(state) = self.layouts_panel.as_mut() else {
            return;
        };
        let current = state.selected.min(count - 1) as i32;
        state.selected = (current + delta).clamp(0, count as i32 - 1) as usize;
        self.dirty = true;
    }

    /// Applies the selected layout to its workspace.
    pub fn layouts_activate_selected(&mut self) {
        let Some(layout) = self.layouts_selected() else {
            return;
        };
        let Some(workspace) = layout.workspace.map(crate::model::ids::WorkspaceId::new) else {
            return;
        };
        if self.workspace.space(workspace).is_none() {
            self.notice = Some(self.tr(keys::layout::LAYOUTS_NOT_FOUND).to_owned());
            return;
        }
        self.focus_workspace(workspace);
        self.restore_workspace_layout(workspace, &layout.name);
        self.layouts_panel = None;
        self.dirty = true;
    }

    /// Starts saving the active workspace as a new layout.
    pub fn layouts_start_save(&mut self) {
        let Some(state) = self.layouts_panel.as_mut() else {
            return;
        };
        let name = format!("Layout {}", self.layouts.len() + 1);
        state.edit = Some((LayoutsEditKind::SaveNew, name));
        self.dirty = true;
    }

    /// Starts renaming the selected layout.
    pub fn layouts_start_rename(&mut self) {
        let Some(layout) = self.layouts_selected() else {
            return;
        };
        if let Some(state) = self.layouts_panel.as_mut() {
            state.edit = Some((LayoutsEditKind::Rename(layout.name.clone()), layout.name));
        }
        self.dirty = true;
    }
}
