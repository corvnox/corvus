// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded TOML config loading with symlink and size rejection.

use std::fs;
use std::path::Path;

use super::error::ConfigError;
use super::schema::CorvusConfig;

/// Maximum config file size in bytes.
pub const MAX_CONFIG_BYTES: usize = 64 * 1024;

/// Loads config from `path`, returning defaults when the file is absent.
pub fn load(path: &Path) -> Result<CorvusConfig, ConfigError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(CorvusConfig::default());
        }
        Err(error) => return Err(ConfigError::new(format!("cannot stat config: {error}"))),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(ConfigError::new("config path must be a regular file"));
    }
    let length = usize::try_from(metadata.len()).unwrap_or(usize::MAX);
    if length > MAX_CONFIG_BYTES {
        return Err(ConfigError::new(format!(
            "config exceeds {MAX_CONFIG_BYTES} bytes"
        )));
    }
    let bytes =
        fs::read(path).map_err(|error| ConfigError::new(format!("read failed: {error}")))?;
    if bytes.len() > MAX_CONFIG_BYTES {
        return Err(ConfigError::new("config exceeds size limit"));
    }
    let text =
        String::from_utf8(bytes).map_err(|_| ConfigError::new("config is not valid UTF-8"))?;
    parse(&text)
}

/// Parses and validates a config document from TOML text.
pub fn parse(text: &str) -> Result<CorvusConfig, ConfigError> {
    if text.len() > MAX_CONFIG_BYTES {
        return Err(ConfigError::new("config exceeds size limit"));
    }
    let config: CorvusConfig = toml::from_str(text)
        .map_err(|error| ConfigError::new(format!("invalid TOML: {}", error.message())))?;
    config.validate()?;
    Ok(config)
}
