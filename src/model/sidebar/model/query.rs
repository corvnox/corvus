// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar filter query editing and scroll offset helpers.

use crate::model::sidebar::filter::sanitize_query;

use super::super::model::SidebarModel;

impl SidebarModel {
    /// Replaces the filter query with sanitized bounded text.
    pub fn set_query(&mut self, query: &str) {
        self.query = sanitize_query(query);
    }

    /// Appends a character to the filter query while bounded.
    pub fn push_query_char(&mut self, ch: char) {
        if !ch.is_control() && self.query.chars().count() < 48 {
            self.query.push(ch);
        }
    }

    /// Removes the last filter character.
    pub fn pop_query_char(&mut self) {
        self.query.pop();
    }

    /// Scrolls the sidebar content by `delta` physical pixels within bounds.
    pub fn scroll_by(&mut self, delta: i32, max: i32) {
        self.scroll = self.scroll.saturating_add(delta).clamp(0, max.max(0));
    }
}
