// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus application state model and divider drag state.

mod anim;
mod app;
mod drag;
mod scroll;

pub use anim::{AnimState, FocusSnapshot};
pub use app::CorvusApp;
pub use drag::DragState;
pub use scroll::ScrollState;
