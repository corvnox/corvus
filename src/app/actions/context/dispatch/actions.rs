// SPDX-License-Identifier: GPL-3.0-or-later

//! Public context menu open/dispatch entry points.

use crate::model::context::{ContextAction, ContextMenuState};
use crate::model::pane::PaneSpec;

use crate::app::state::CorvusApp;

use super::{folder, tab};

impl CorvusApp {
    /// Builds and opens a context menu at pointer coordinates when a target exists.
    pub fn open_context_at(&mut self, x: i32, y: i32) {
        self.dismiss_overlays();
        if let Some(target) = super::super::target::context_target_at(self, x, y) {
            self.context = Some(ContextMenuState::open(target, x, y, self.language));
            self.adjust_context_enabled();
            self.dirty = true;
        }
    }

    /// Dispatches a chosen context menu action.
    pub fn dispatch_context(&mut self, action: ContextAction) {
        self.context = None;
        self.modal = None;
        match action {
            ContextAction::OpenHere(path) => self.open_folder_tab(path),
            ContextAction::SplitHere { path, axis } => {
                self.split_active(axis, PaneSpec::local(Some(path)));
            }
            ContextAction::CopySelection(pane) => self.copy_selection_for(pane),
            ContextAction::PasteClipboard(pane) => self.paste_clipboard_for(pane),
            ContextAction::SplitPane { tab, pane, axis } => {
                self.focus_pane(tab, pane);
                let cwd = self.workspace.spec(pane).and_then(|spec| spec.cwd.clone());
                self.split_active(axis, PaneSpec::local(cwd));
            }
            ContextAction::ToggleZoomPane { tab, pane } => {
                self.focus_pane(tab, pane);
                self.toggle_zoom();
            }
            other if folder::dispatch(self, &other) => {}
            other if tab::dispatch(self, &other) => {}
            _ => {}
        }
        self.dirty = true;
    }
}
