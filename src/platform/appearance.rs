// SPDX-License-Identifier: GPL-3.0-or-later

//! Host light/dark appearance detection with deterministic unknown fallback.

/// Operating system light/dark appearance signal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SystemAppearance {
    /// Light system appearance.
    Light,
    /// Dark system appearance.
    Dark,
    /// Unknown appearance (fallback to configured dark preset).
    #[default]
    Unknown,
}

impl SystemAppearance {
    /// Stable lowercase name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::Unknown => "unknown",
        }
    }

    /// Parses `light`/`dark` case-insensitively.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

/// Detects the host appearance (env/GTK fallback; native portal/registry seam).
#[must_use]
pub fn detect_system_appearance() -> SystemAppearance {
    if let Ok(raw) = std::env::var("CORVUS_SYSTEM_APPEARANCE")
        && let Some(appearance) = SystemAppearance::parse(&raw)
    {
        return appearance;
    }
    if let Ok(theme) = std::env::var("GTK_THEME") {
        let lower = theme.to_ascii_lowercase();
        if lower.contains("dark") {
            return SystemAppearance::Dark;
        }
        if lower.contains("light") {
            return SystemAppearance::Light;
        }
    }
    if let Ok(fgbg) = std::env::var("COLORFGBG")
        && let Some(bg) = fgbg.rsplit(';').next()
        && let Ok(value) = bg.trim().parse::<u8>()
    {
        return if value < 8 {
            SystemAppearance::Dark
        } else {
            SystemAppearance::Light
        };
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(value) = std::env::var("AppleInterfaceStyle")
            && value.eq_ignore_ascii_case("dark")
        {
            return SystemAppearance::Dark;
        }
    }
    SystemAppearance::Unknown
}

/// Detects OS high-contrast/forced-colors preference (env override fallback).
#[must_use]
pub fn detect_high_contrast() -> bool {
    if let Ok(value) = std::env::var("CORVUS_HIGH_CONTRAST") {
        let lower = value.trim().to_ascii_lowercase();
        if matches!(lower.as_str(), "1" | "true" | "yes" | "on") {
            return true;
        }
        if matches!(lower.as_str(), "0" | "false" | "no" | "off") {
            return false;
        }
    }
    false
}
