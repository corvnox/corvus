// SPDX-License-Identifier: GPL-3.0-or-later

//! Collapsible sidebar sections.

/// Sections shown in the Corvus sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SidebarSection {
    /// Workspaces with nested terminal tabs.
    Workspaces,
    /// Favorite local folders.
    Favorites,
    /// Saved SSH connections.
    Ssh,
    /// Local shell profiles.
    Profiles,
    /// Recently opened folders.
    Recent,
}

impl SidebarSection {
    /// All sections in display order.
    pub const ALL: [Self; 5] = [
        Self::Workspaces,
        Self::Favorites,
        Self::Ssh,
        Self::Profiles,
        Self::Recent,
    ];

    /// Index into the collapsed-state array.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Workspaces => 0,
            Self::Favorites => 1,
            Self::Ssh => 2,
            Self::Profiles => 3,
            Self::Recent => 4,
        }
    }

    /// Uppercase section heading.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Workspaces => "WORKSPACES",
            Self::Favorites => "FAVORITES",
            Self::Ssh => "SSH",
            Self::Profiles => "PROFILES",
            Self::Recent => "RECENT",
        }
    }
}
