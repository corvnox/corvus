// SPDX-License-Identifier: GPL-3.0-or-later

//! Host OS kind, primary modifier and chord matching helpers.

/// Supported host operating systems.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostKind {
    /// Linux (Wayland/X11) host.
    Linux,
    /// Windows host.
    Windows,
    /// macOS host.
    Macos,
}

impl HostKind {
    /// Primary shortcut modifier label for the host.
    #[must_use]
    pub const fn primary_label(self) -> &'static str {
        match self {
            Self::Linux | Self::Windows => "Ctrl",
            Self::Macos => "Cmd",
        }
    }

    /// Whether the host uses Cmd as primary shortcut modifier.
    #[must_use]
    pub const fn primary_is_cmd(self) -> bool {
        matches!(self, Self::Macos)
    }
}

/// Detected host operating system.
#[must_use]
pub const fn host() -> HostKind {
    #[cfg(target_os = "windows")]
    {
        HostKind::Windows
    }
    #[cfg(target_os = "macos")]
    {
        HostKind::Macos
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        HostKind::Linux
    }
}

/// Resolves a chord modifier pair against the host primary modifier.
#[must_use]
pub fn modifiers_match(
    chord_ctrl: bool,
    chord_alt: bool,
    mods_ctrl: bool,
    mods_alt: bool,
    mods_sup: bool,
) -> bool {
    let primary = if host().primary_is_cmd() {
        mods_sup
    } else {
        mods_ctrl
    };
    primary == chord_ctrl && mods_alt == chord_alt
}
