// SPDX-License-Identifier: GPL-3.0-or-later

//! Inline text edits and bounded numeric stepping for settings.

use crate::config::CorvusConfig;

/// Applies an inline font family edit (empty clears to system default).
pub fn apply_family(cfg: &mut CorvusConfig, raw: &str) -> Result<(), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        cfg.font.family = None;
    } else if trimmed.len() > 128 || trimmed.chars().any(char::is_control) {
        return Err("invalid font family".into());
    } else {
        cfg.font.family = Some(trimmed.to_owned());
    }
    cfg.validate().map_err(|error| error.to_string())
}

pub(super) fn step_u32(value: &mut u32, delta: i32, step: u32, low: u32, high: u32) {
    let change = delta.saturating_mul(step as i32);
    *value = (i64::from(*value) + i64::from(change)).clamp(low as i64, high as i64) as u32;
}
