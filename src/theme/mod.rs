// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus theme presets and resolved color tokens.

mod background;
mod contrast;
mod exchange;
mod preset;
mod resolve;
mod spec;
mod validate;

pub use background::BackgroundMode;
pub use contrast::{contrast_ratio, indicator_ok, text_ok};
pub use exchange::{MAX_THEME_TOML_BYTES, export_toml, import_toml};
pub use preset::ThemePreset;
pub use resolve::ResolvedTheme;
pub use spec::ThemeSpec;
pub use validate::{is_valid_hex, parse_hex};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_contrast;
