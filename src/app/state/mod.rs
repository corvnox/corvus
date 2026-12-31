// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus application state: models, runtime panes and persistence paths.

mod construct;
mod controls;
mod model;
mod spawn;
mod startup;

pub use model::{CorvusApp, DragState, FocusSnapshot};
pub use startup::open_folder;
