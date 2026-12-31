// SPDX-License-Identifier: GPL-3.0-or-later

//! Whether the cursor animation should schedule redraws.

use crate::app::state::CorvusApp;

impl CorvusApp {
    /// Whether cursor animation should schedule ~30fps redraws.
    #[must_use]
    pub fn cursor_anim_active(&self) -> bool {
        crate::terminal::cursor_animates(&self.config)
            && self
                .workspace
                .active()
                .is_some_and(|tab| self.runtimes.contains_key(&tab.active_pane))
    }
}
