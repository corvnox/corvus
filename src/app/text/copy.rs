// SPDX-License-Identifier: GPL-3.0-or-later

//! Selection copy and keyboard copy-mode lifecycle.

use crate::app::state::CorvusApp;
use crate::i18n::keys;
use crate::model::ids::PaneId;

impl CorvusApp {
    /// Clears selections, copy mode and search overlays on every pane.
    pub fn clear_text_overlays(&mut self) {
        for state in self.text.panes.values_mut() {
            state.selection.clear();
            state.copy_mode.exit();
            state.search_open = false;
            state.search.invalidate();
        }
        self.text.selecting = None;
        self.text.scrollbar = None;
        self.dirty = true;
    }

    /// Copies the active pane's selection to the clipboard.
    pub fn copy_selection(&mut self) {
        let Some(pane) = self.active_text_pane() else {
            self.finish_copy(None);
            return;
        };
        let text = self.selection_text_for(pane);
        self.finish_copy(text);
    }

    /// Copies the selection of a specific pane to the clipboard.
    pub fn copy_selection_for(&mut self, pane: PaneId) {
        let text = self.selection_text_for(pane);
        self.finish_copy(text);
    }

    /// Extracts selected text for `pane` from its live runtime.
    #[must_use]
    pub fn selection_text_for(&self, pane: PaneId) -> Option<String> {
        let state = self.text.panes.get(&pane)?;
        let runtime = self.runtimes.get(&pane)?;
        runtime.selection_text(&state.selection)
    }

    /// Toggles keyboard copy mode in the active pane.
    pub fn toggle_copy_mode(&mut self) {
        if self.copy_mode_pane().is_some() {
            for state in self.text.panes.values_mut() {
                state.copy_mode.exit();
            }
            self.dirty = true;
            return;
        }
        let Some(pane) = self.active_text_pane() else {
            return;
        };
        let Some((cols, rows)) = self
            .runtimes
            .get(&pane)
            .map(|runtime| (runtime.cols, runtime.rows))
        else {
            self.notice = Some(self.tr(keys::notice::NOTICE_NO_SESSION).to_owned());
            return;
        };
        let state = self.pane_text_mut(pane);
        state.search_open = false;
        state.copy_mode.enter(cols, rows);
        self.dirty = true;
    }
}
