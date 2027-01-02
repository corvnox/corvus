// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus config schema documents.

mod features;
mod root;
pub mod theme;
mod ui;

pub use features::{
    CursorConfig, CursorShape, CursorStyle, FilesConfig, MotionConfig, ProfileConfig,
    ShortcutsConfig, SshConfig,
};
pub use root::{CONFIG_SCHEMA, CorvusConfig};
pub use theme::{TOKEN_NAMES, ThemeConfig, set_token, token_value};
pub use ui::{Density, FontConfig, LayoutConfig, RestoreConfig, UiConfig};
