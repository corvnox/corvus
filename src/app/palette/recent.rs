// SPDX-License-Identifier: GPL-3.0-or-later

//! Recent palette action identifiers persisted in state.

use crate::app::state::CorvusApp;

const MAX_RECENT_ACTIONS: usize = 16;

impl CorvusApp {
    /// Records a palette action identifier at the front of recents.
    pub fn record_recent_action(&mut self, id: &str) {
        if id.is_empty() || id.len() > 128 || id.chars().any(char::is_control) {
            return;
        }
        self.recent_actions.retain(|item| item != id);
        self.recent_actions.insert(0, id.to_owned());
        self.recent_actions.truncate(MAX_RECENT_ACTIONS);
    }

    /// Rank of `id` in recents (0 = most recent), if present.
    #[must_use]
    pub fn recent_rank(&self, id: &str) -> Option<usize> {
        self.recent_actions.iter().position(|item| item == id)
    }
}
