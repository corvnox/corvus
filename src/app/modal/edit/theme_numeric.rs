// SPDX-License-Identifier: GPL-3.0-or-later
//! Numeric theme control labels, values and bounded editing.
use crate::config::ThemeConfig;
use crate::i18n::{Language, keys, text};
/// Number of numeric theme controls.
pub const NUMERIC_COUNT: usize = 4;
/// Localized labels for numeric theme controls.
#[must_use]
pub fn numeric_labels(lang: Language) -> [&'static str; NUMERIC_COUNT] {
    [
        text(lang, keys::layout::THEME_OPACITY),
        text(lang, keys::layout::THEME_RADIUS),
        text(lang, keys::layout::THEME_DIVIDER_WIDTH),
        text(lang, keys::layout::THEME_DIVIDER_RADIUS),
    ]
}
/// Current textual value of a numeric theme control.
#[must_use]
pub fn numeric_value(theme: &ThemeConfig, index: usize) -> String {
    match index {
        0 => format!("{:.2}", theme.opacity),
        1 => theme.radius.to_string(),
        2 => theme.divider_visual_width.to_string(),
        3 => theme.divider_radius.to_string(),
        _ => String::new(),
    }
}
/// Applies a numeric control from text with strict range validation.
pub fn set_numeric(
    theme: &mut ThemeConfig,
    index: usize,
    raw: &str,
    lang: Language,
) -> Result<(), String> {
    let trimmed = raw.trim();
    let err = |key: &str| text(lang, key).to_owned();
    if trimmed.is_empty() {
        return Err(err(keys::messages::ERROR_VALUE_REQUIRED));
    }
    match index {
        0 => {
            let value: f32 = trimmed
                .parse()
                .map_err(|_| err(keys::messages::ERROR_OPACITY))?;
            if !value.is_finite() || !(0.2..=1.0).contains(&value) {
                return Err(err(keys::messages::ERROR_OPACITY));
            }
            theme.opacity = value;
        }
        1 => theme.radius = parse_u32(trimmed, 0, 24, &err(keys::messages::ERROR_RADIUS))?,
        2 => {
            theme.divider_visual_width =
                parse_u32(trimmed, 1, 8, &err(keys::messages::ERROR_DIVIDER_WIDTH))?
        }
        3 => {
            theme.divider_radius =
                parse_u32(trimmed, 0, 8, &err(keys::messages::ERROR_DIVIDER_RADIUS))?
        }
        _ => return Err(err(keys::messages::ERROR_UNKNOWN_FIELD)),
    }
    Ok(())
}
/// Steps a numeric control up or down while clamped to its valid range.
pub fn step_numeric(theme: &mut ThemeConfig, index: usize, direction: i32) {
    match index {
        0 => {
            let step = 0.05 * direction as f32;
            theme.opacity = (theme.opacity + step).clamp(0.2, 1.0);
            theme.opacity = (theme.opacity * 100.0).round() / 100.0;
        }
        1 => {
            let next = theme.radius as i32 + direction;
            theme.radius = next.clamp(0, 24) as u32;
        }
        2 => {
            let next = theme.divider_visual_width as i32 + direction;
            theme.divider_visual_width = next.clamp(1, 8) as u32;
        }
        3 => {
            let next = theme.divider_radius as i32 + direction;
            theme.divider_radius = next.clamp(0, 8) as u32;
        }
        _ => {}
    }
}
fn parse_u32(text: &str, low: u32, high: u32, error: &str) -> Result<u32, String> {
    let value: u32 = text.parse().map_err(|_| error.to_owned())?;
    if (low..=high).contains(&value) {
        Ok(value)
    } else {
        Err(error.to_owned())
    }
}
