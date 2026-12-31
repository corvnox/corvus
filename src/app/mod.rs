// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus application state, actions, input routing and persistence.

mod geometry;
mod input;
mod modal;
mod motion;
mod navigation;
mod options;
mod palette;
mod panes;
mod persist;
pub mod smoke;
mod state;
mod tabs;
mod view;
mod workspaces;

mod a11y;
mod actions;
mod drag;
mod drop;
mod i18n;
mod inline;
mod layouts;

pub use options::AppOptions;
pub use state::{CorvusApp, DragState, open_folder};
