// SPDX-License-Identifier: GPL-3.0-or-later

//! UI chrome, font and layout config validation.

use super::super::error::ConfigError;
use super::super::schema::CorvusConfig;
use super::check::{in_range_u32, validate_string};

pub(super) fn validate_ui(config: &CorvusConfig) -> Result<(), ConfigError> {
    let ui = &config.ui;
    in_range_u32("ui.sidebar_width", ui.sidebar_width, 160, 480)?;
    in_range_u32("ui.tab_bar_height", ui.tab_bar_height, 28, 72)?;
    in_range_u32("ui.terminal_tab_height", ui.terminal_tab_height, 24, 64)?;
    in_range_u32("ui.border_width", ui.border_width, 0, 12)?;
    in_range_u32("ui.divider_width", ui.divider_width, 2, 16)?;
    in_range_u32("ui.pane_gap", ui.pane_gap, 2, 24)?;
    in_range_u32("ui.pane_radius", ui.pane_radius, 0, 24)?;
    let font = &config.font;
    if !font.size.is_finite() || !(6.0..=32.0).contains(&font.size) {
        return Err(ConfigError::new("font.size must be in 6.0..=32.0"));
    }
    in_range_u32("font.padding", font.padding, 0, 16)?;
    if let Some(path) = &font.path {
        validate_string("font.path", path, 4096)?;
    }
    if let Some(family) = &font.family {
        validate_string("font.family", family, 128)?;
    }
    Ok(())
}

pub(super) fn validate_layout(config: &CorvusConfig) -> Result<(), ConfigError> {
    let layout = &config.layout;
    if !(1..=crate::model::workspace::MAX_PANES).contains(&layout.max_panes) {
        return Err(ConfigError::new("layout.max_panes is out of range"));
    }
    in_range_u32("layout.min_pane_px", layout.min_pane_px, 40, 400)?;
    if !(2..=16).contains(&layout.divider_hit_px) {
        return Err(ConfigError::new("layout.divider_hit_px must be in 2..=16"));
    }
    Ok(())
}
