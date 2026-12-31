// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor and local shell profile config validation.

use crate::model::profile::{MAX_PROFILE_ARGS, MAX_PROFILE_NAME_CHARS, MAX_PROFILES};

use super::super::error::ConfigError;
use super::super::schema::{CorvusConfig, ProfileConfig};
use super::check::{in_range_u32, validate_string};

pub(super) fn validate_cursor(config: &CorvusConfig) -> Result<(), ConfigError> {
    in_range_u32(
        "cursor.blink_period_ms",
        config.cursor.blink_period_ms,
        200,
        5000,
    )
}

pub(super) fn validate_profiles(profiles: &[ProfileConfig]) -> Result<(), ConfigError> {
    if profiles.len() > MAX_PROFILES {
        return Err(ConfigError::new(format!(
            "profiles exceeds {MAX_PROFILES} entries"
        )));
    }
    for entry in profiles {
        validate_string("profiles.name", &entry.name, MAX_PROFILE_NAME_CHARS)?;
        validate_string("profiles.program", &entry.program, 1024)?;
        if entry.program.starts_with('-') {
            return Err(ConfigError::new("profiles.program must not start with '-'"));
        }
        if entry.args.len() > MAX_PROFILE_ARGS {
            return Err(ConfigError::new("profiles.args exceeds limit"));
        }
        for arg in &entry.args {
            validate_string("profiles.args", arg, 1024)?;
        }
        if let Some(cwd) = &entry.cwd {
            validate_string("profiles.cwd", cwd, 4096)?;
        }
    }
    Ok(())
}
