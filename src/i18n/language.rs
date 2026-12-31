// SPDX-License-Identifier: GPL-3.0-or-later

//! Language resolution with English as default and final fallback.

use serde::{Deserialize, Serialize};

/// Configured UI language setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LanguageSetting {
    /// English (default).
    #[default]
    En,
    /// Spanish.
    Es,
    /// Detect from the process locale, falling back to English.
    Auto,
}

impl LanguageSetting {
    /// Resolves the concrete catalog language.
    #[must_use]
    pub fn resolve(self, locale: Option<&str>) -> Language {
        match self {
            Self::En => Language::En,
            Self::Es => Language::Es,
            Self::Auto => detect_locale(locale.unwrap_or("")),
        }
    }
}

/// Concrete catalog language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Language {
    /// English catalog (default/fallback).
    #[default]
    En,
    /// Spanish catalog.
    Es,
}

/// Resolves a language setting using the given locale string.
#[must_use]
pub fn resolve(setting: LanguageSetting, locale: Option<&str>) -> Language {
    setting.resolve(locale)
}

fn detect_locale(locale: &str) -> Language {
    let normalized = locale.trim().to_ascii_lowercase();
    if normalized.starts_with("es") || normalized.starts_with("spanish") {
        Language::Es
    } else {
        Language::En
    }
}
