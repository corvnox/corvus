// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollback search overlay open/close lifecycle.

use window::ui::SearchState;

use crate::app::state::CorvusApp;
use crate::i18n::keys;

impl CorvusApp {
    /// Opens the inline scrollback search overlay on the active pane.
    pub fn open_search(&mut self) {
        let Some(pane) = self.active_text_pane() else {
            return;
        };
        if !self.runtimes.get(&pane).is_some_and(|rt| rt.is_live()) {
            self.notice = Some(self.tr(keys::notice::NOTICE_NO_SESSION).to_owned());
            self.dirty = true;
            return;
        }
        for state in self.text.panes.values_mut() {
            state.search_open = false;
            state.copy_mode.exit();
        }
        let state = self.pane_text_mut(pane);
        state.search_open = true;
        state.search = SearchState::default();
        self.dirty = true;
    }

    /// Closes the search overlay and resets its query.
    pub fn close_search(&mut self) {
        let Some(pane) = self.search_pane() else {
            return;
        };
        if let Some(state) = self.text.panes.get_mut(&pane) {
            state.search_open = false;
            state.search.clear_query();
            state.search.invalidate();
        }
        self.dirty = true;
    }
}
