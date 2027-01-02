// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings panel and keymap editor state.

use crate::config::CorvusConfig;

/// Active settings tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTab {
    /// General configuration fields.
    General,
    /// Keymap chord editor.
    Keys,
}

/// Open settings overlay state with working config for live preview.
pub struct SettingsState {
    /// Active tab.
    pub tab: SettingsTab,
    /// Working config applied live while editing.
    pub working: CorvusConfig,
    /// Original saved config restored on cancel/revert.
    pub original: CorvusConfig,
    /// Selected visible row index.
    pub selected: usize,
    /// Scroll offset in physical pixels.
    pub scroll: i32,
    /// Filter query string.
    pub filter: String,
    /// Whether the filter field owns keyboard input.
    pub search_focused: bool,
    /// Shortcut entry index currently capturing a chord.
    pub capture: Option<usize>,
    /// Inline text edit buffer (font family).
    pub editing: Option<String>,
    /// Inline validation error message.
    pub error: Option<String>,
}
