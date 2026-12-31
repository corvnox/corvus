// SPDX-License-Identifier: GPL-3.0-or-later

//! Active pane kernel event polling helper used by smoke and tests.

use super::super::state::CorvusApp;

impl CorvusApp {
    /// Pumps panes and applies kernel events (including graphics) before a frame.
    pub fn poll_terminal_events(&mut self) {
        self.pump_all();
    }
}
