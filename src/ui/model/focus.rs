// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard focus area for visible chrome focus rings.

/// Focusable chrome area drawn with a 2 px focus ring.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FocusArea {
    /// Top workspace bar.
    Workspaces,
    /// Terminal tab strip.
    Tabs,
    /// Sidebar panel.
    Sidebar,
    /// Pane area (active pane border).
    #[default]
    Pane,
    /// An open overlay panel.
    Overlay,
}
