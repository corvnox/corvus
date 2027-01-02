// SPDX-License-Identifier: GPL-3.0-or-later

//! Root config validation entry and shared range/string checks.

use super::super::error::ConfigError;
use super::super::schema::{CONFIG_SCHEMA, CorvusConfig};

impl CorvusConfig {
    /// Validates schema version, ranges, tokens and profiles.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.schema != CONFIG_SCHEMA {
            return Err(ConfigError::new(format!(
                "unsupported schema {} (expected {CONFIG_SCHEMA})",
                self.schema
            )));
        }
        super::ui::validate_ui(self)?;
        super::ui::validate_layout(self)?;
        super::theme::validate_theme(&self.theme)?;
        super::theme::validate_ssh(&self.ssh)?;
        super::super::shortcuts::validate_shortcuts(&self.shortcuts)?;
        super::files::validate_files(self)?;
        super::profiles::validate_cursor(self)?;
        super::profiles::validate_profiles(&self.profiles)
    }
}

pub(super) fn in_range_u32(name: &str, value: u32, low: u32, high: u32) -> Result<(), ConfigError> {
    if (low..=high).contains(&value) {
        Ok(())
    } else {
        Err(ConfigError::new(format!(
            "{name} must be in {low}..={high}, got {value}"
        )))
    }
}

pub(super) fn validate_string(name: &str, value: &str, max: usize) -> Result<(), ConfigError> {
    if value.is_empty() || value.len() > max || value.chars().any(char::is_control) {
        return Err(ConfigError::new(format!("invalid {name}")));
    }
    Ok(())
}
