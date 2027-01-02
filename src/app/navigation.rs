// SPDX-License-Identifier: GPL-3.0-or-later

//! Navigation and tab metadata mutations: focus, zoom, rename, pin, move.

use crate::model::ids::{PaneId, TabId};

use super::state::{CorvusApp, FocusArea};

impl CorvusApp {
    /// Focuses a tab by id.
    pub fn focus_tab(&mut self, tab: TabId) {
        self.scroll.tab = 0;
        self.focus_area = FocusArea::Tabs;
        if self.workspace.focus_tab(tab) {
            self.dirty = true;
            self.persist();
        }
    }

    /// Focuses a pane inside its tab and activates the tab.
    pub fn focus_pane(&mut self, tab: TabId, pane: PaneId) {
        self.focus_area = FocusArea::Pane;
        if self.workspace.focus_pane(tab, pane) {
            self.dirty = true;
            self.persist();
        }
    }

    /// Cycles focus across top tabs.
    pub fn cycle_tab(&mut self, backwards: bool) {
        self.scroll.tab = 0;
        self.workspace.cycle_tab(backwards);
        self.dirty = true;
        self.persist();
    }

    /// Cycles focus across split panes.
    pub fn cycle_pane(&mut self, backwards: bool) {
        self.workspace.cycle_pane(backwards);
        self.dirty = true;
        self.persist();
    }

    /// Toggles zoom on the focused pane.
    pub fn toggle_zoom(&mut self) {
        self.workspace.toggle_zoom();
        self.dirty = true;
    }

    /// Renames a tab with sanitized bounded text.
    pub fn rename_tab(&mut self, tab: TabId, title: &str) {
        if let Some(tab) = self.workspace.tab_mut(tab) {
            tab.rename(title);
            self.dirty = true;
            self.persist();
        }
    }

    /// Toggles the pinned state of a tab.
    pub fn toggle_pin(&mut self, tab: TabId) {
        let mut pinned = false;
        if let Some(tab) = self.workspace.tab_mut(tab) {
            tab.pinned = !tab.pinned;
            pinned = tab.pinned;
        }
        if pinned {
            self.workspace.reorder_tab(tab, 0);
        }
        self.dirty = true;
        self.persist();
    }

    /// Moves a tab to a strip index.
    pub fn move_tab(&mut self, tab: TabId, index: usize) {
        self.workspace.reorder_tab(tab, index);
        self.dirty = true;
        self.persist();
    }

    /// Toggles sidebar visibility.
    pub fn toggle_sidebar(&mut self) {
        self.sidebar.visible = !self.sidebar.visible;
        self.dirty = true;
        self.persist();
    }

    /// Clears transient overlays (context menu, palette, search focus).
    pub fn dismiss_overlays(&mut self) {
        self.context = None;
        self.palette = None;
        self.search_focused = false;
        self.drag = None;
    }
}
