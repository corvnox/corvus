// SPDX-License-Identifier: GPL-3.0-or-later

//! Horizontal scroll offsets for workspace and terminal tab bars.

/// Physical pixel scroll offsets for chrome strips.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollState {
    /// Top workspace bar scroll.
    pub workspace: i32,
    /// Terminal tab strip scroll.
    pub tab: i32,
}
