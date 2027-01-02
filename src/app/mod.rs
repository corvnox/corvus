// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus application state, actions, input routing and persistence.

mod geometry;
mod input;
mod islands;
mod modal;
mod motion;
mod navigation;
mod options;
mod palette;
mod panes;
mod persist;
mod reopen;
mod settings;
pub mod smoke;
mod state;
mod tabs;
mod text;
mod view;
mod workspaces;

mod a11y;
mod a11y_bridge;
mod actions;
mod detached;
mod drag;
mod drop;
mod files;
mod i18n;
mod inline;
mod layouts;
mod welcome;

pub use a11y_bridge::{A11yBridge, SystemA11yBridge};
pub use files::{FilesMode, FilesPanelState};
pub use options::AppOptions;
pub use palette::{PaletteEntry, PaletteKind, PaletteState};
pub use settings::{SettingsState, SettingsTab};
pub use state::{CorvusApp, DragState, FocusArea, open_folder};
pub use welcome::WelcomeState;
