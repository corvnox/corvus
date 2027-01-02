// SPDX-License-Identifier: GPL-3.0-or-later

//! File tree and preview config bounds validation.

use super::super::error::ConfigError;
use super::super::schema::CorvusConfig;
use super::check::in_range_u32;

pub(super) fn validate_files(config: &CorvusConfig) -> Result<(), ConfigError> {
    let files = &config.files;
    in_range_u32("files.max_depth", files.max_depth, 1, 16)?;
    in_range_u32("files.max_entries", files.max_entries, 64, 10000)?;
    in_range_u32(
        "files.preview_max_bytes",
        files.preview_max_bytes,
        1024,
        1_048_576,
    )?;
    in_range_u32("files.preview_max_lines", files.preview_max_lines, 50, 2000)?;
    Ok(())
}
