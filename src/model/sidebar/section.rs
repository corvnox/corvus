// SPDX-License-Identifier: GPL-3.0-or-later

//! Collapsible sidebar sections.

/// Sections shown in the Corvus sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SidebarSection {
    /// Favorite local folders.
    Favorites,
    /// Saved SSH connections.
    Ssh,
    /// Local shell profiles.
    Profiles,
    /// Recently opened folders.
    Recent,
    /// Currently open sessions/panes.
    Sessions,
}

impl SidebarSection {
    /// All sections in display order.
    pub const ALL: [Self; 5] = [
        Self::Favorites,
        Self::Ssh,
        Self::Profiles,
        Self::Recent,
        Self::Sessions,
    ];

    /// Index into the collapsed-state array.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Favorites => 0,
            Self::Ssh => 1,
            Self::Profiles => 2,
            Self::Recent => 3,
            Self::Sessions => 4,
        }
    }

    /// Uppercase section heading.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Favorites => "FAVORITES",
            Self::Ssh => "SSH",
            Self::Profiles => "PROFILES",
            Self::Recent => "RECENT",
            Self::Sessions => "SESSIONS",
        }
    }
}
