// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme token and SSH config validation.

use crate::theme::is_valid_hex;

use super::super::error::ConfigError;
use super::super::schema::{SshConfig, ThemeConfig};
use super::check::{in_range_u32, validate_string};

pub(super) fn validate_theme(theme: &ThemeConfig) -> Result<(), ConfigError> {
    for (name, value) in theme.token_overrides() {
        if let Some(value) = value
            && !is_valid_hex(value)
        {
            return Err(ConfigError::new(format!("theme.{name} must be #rrggbb")));
        }
    }
    for (key, value) in &theme.ansi {
        if key.parse::<usize>().map_or(true, |index| index >= 16) || !is_valid_hex(value) {
            return Err(ConfigError::new(format!(
                "theme.ansi.{key} must be a 0..15 index with #rrggbb"
            )));
        }
    }
    if !theme.opacity.is_finite() || !(0.2..=1.0).contains(&theme.opacity) {
        return Err(ConfigError::new("theme.opacity must be in 0.2..=1.0"));
    }
    in_range_u32("theme.radius", theme.radius, 0, 24)?;
    in_range_u32(
        "theme.divider_visual_width",
        theme.divider_visual_width,
        1,
        8,
    )?;
    in_range_u32("theme.divider_radius", theme.divider_radius, 0, 8)?;
    Ok(())
}

pub(super) fn validate_ssh(ssh: &SshConfig) -> Result<(), ConfigError> {
    if let Some(helper) = &ssh.helper {
        validate_string("ssh.helper", helper, 256)?;
        if helper.chars().any(char::is_whitespace) {
            return Err(ConfigError::new("ssh.helper must not contain whitespace"));
        }
    }
    Ok(())
}
