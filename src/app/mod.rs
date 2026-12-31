// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus application state, actions, input routing and persistence.

mod geometry;
mod input;
mod modal;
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

mod actions;
mod drag;
mod drop;
mod inline;

pub use options::AppOptions;
pub use state::{CorvusApp, open_folder};
