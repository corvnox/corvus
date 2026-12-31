// SPDX-License-Identifier: GPL-3.0-or-later

//! Host/OS platform adapter boundary (paths, primary modifier, capabilities).

mod paths;

use crate::theme::{BackgroundMode, ResolvedTheme};

pub use paths::{config_base, state_base};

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

/// Effective background opacity with an opaque fallback for solid mode.
#[must_use]
pub fn effective_opacity(theme: ResolvedTheme) -> f32 {
    if theme.opacity.is_finite() {
        theme.opacity.clamp(0.2, 1.0)
    } else {
        1.0
    }
}

/// Whether a background mode requests layered transparency.
#[must_use]
pub const fn transparent_request(theme: ResolvedTheme) -> bool {
    theme.opacity < 1.0 && !matches!(theme.background_mode, BackgroundMode::Solid)
}

#[cfg(test)]
mod tests;
