// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar item identities shared by hit testing and context menus.

use crate::model::ids::PaneId;

/// A clickable sidebar row entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SidebarItem {
    /// Favorite folder at index.
    Favorite(usize),
    /// SSH profile by name.
    Ssh(String),
    /// Local shell profile at index.
    Profile(usize),
    /// Recent folder at index.
    Recent(usize),
    /// Open terminal session by pane id.
    Session(PaneId),
}

impl SidebarItem {
    /// Stable key for selection/filter comparisons.
    #[must_use]
    pub fn key(&self) -> String {
        match self {
            Self::Favorite(index) => format!("fav:{index}"),
            Self::Ssh(name) => format!("ssh:{name}"),
            Self::Profile(index) => format!("profile:{index}"),
            Self::Recent(index) => format!("recent:{index}"),
            Self::Session(pane) => format!("session:{}", pane.get()),
        }
    }
}
