// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace and terminal tab cycling.

use super::super::model::Workspace;

impl Workspace {
    /// Cycles active workspace with optional wrap.
    pub fn cycle_space(&mut self, backwards: bool) {
        if self.spaces.len() < 2 {
            return;
        }
        let index = self
            .active_space
            .and_then(|id| self.spaces.iter().position(|space| space.id == id))
            .unwrap_or(0);
        let len = self.spaces.len();
        let next = if backwards {
            (index + len - 1) % len
        } else {
            (index + 1) % len
        };
        let id = self.spaces[next].id;
        self.focus_space(id);
    }

    /// Cycles focus across terminal tabs of the active workspace.
    pub fn cycle_tab(&mut self, backwards: bool) {
        let Some(space) = self.active_space_mut() else {
            return;
        };
        if space.tabs.len() < 2 {
            return;
        }
        let index = space
            .active_tab
            .and_then(|id| space.tabs.iter().position(|tab| tab.id == id))
            .unwrap_or(0);
        let len = space.tabs.len();
        let next = if backwards {
            (index + len - 1) % len
        } else {
            (index + 1) % len
        };
        let id = space.tabs[next].id;
        space.active_tab = Some(id);
        if let Some(tab) = space.active_mut() {
            tab.attention = false;
        }
    }
}
