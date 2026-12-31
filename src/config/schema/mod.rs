// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus config schema documents.

mod features;
mod root;
mod theme;
mod ui;

pub use features::{
    CursorConfig, CursorShape, CursorStyle, MotionConfig, ProfileConfig, SshConfig,
};
pub use root::{CONFIG_SCHEMA, CorvusConfig};
pub use theme::ThemeConfig;
pub use ui::{FontConfig, LayoutConfig, RestoreConfig, UiConfig};
