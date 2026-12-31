// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded theme TOML import/export with strict validation.

use crate::config::{CorvusConfig, ThemeConfig};

/// Maximum accepted theme TOML size in bytes.
pub const MAX_THEME_TOML_BYTES: usize = 16 * 1024;

/// Serializes a theme to bounded TOML.
pub fn export_toml(theme: &ThemeConfig) -> Result<String, String> {
    validate_theme(theme)?;
    let text = toml::to_string_pretty(theme).map_err(|error| error.to_string())?;
    if text.len() > MAX_THEME_TOML_BYTES {
        return Err(String::from("theme TOML exceeds size limit"));
    }
    Ok(text)
}

/// Parses and validates an untrusted theme TOML document.
pub fn import_toml(raw: &str) -> Result<ThemeConfig, String> {
    if raw.is_empty() || raw.len() > MAX_THEME_TOML_BYTES {
        return Err(String::from("theme TOML size out of range"));
    }
    let theme: ThemeConfig = toml::from_str(raw).map_err(|error| error.to_string())?;
    validate_theme(&theme)?;
    Ok(theme)
}

/// Validates tokens, numeric bounds and theme schema.
pub fn validate_theme(theme: &ThemeConfig) -> Result<(), String> {
    let config = CorvusConfig {
        theme: theme.clone(),
        ..CorvusConfig::default()
    };
    config.validate().map_err(|error| error.to_string())
}
