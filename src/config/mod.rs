// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus configuration: validated TOML separate from persisted state.

mod error;
mod load;
mod paths;
mod save;
mod schema;
pub(crate) mod shortcuts;
mod validate;

pub use error::ConfigError;
pub use load::{MAX_CONFIG_BYTES, load, parse};
pub use paths::{config_path, parent_dir, state_path};
pub use save::save_atomic;
pub use schema::{
    CONFIG_SCHEMA, CorvusConfig, CursorConfig, CursorShape, CursorStyle, Density, FilesConfig,
    FontConfig, LayoutConfig, MotionConfig, ProfileConfig, RestoreConfig, ShortcutsConfig,
    SshConfig, TOKEN_NAMES, ThemeConfig, UiConfig, set_token, token_value,
};

#[cfg(test)]
mod tests;
