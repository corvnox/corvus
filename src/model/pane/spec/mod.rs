// SPDX-License-Identifier: GPL-3.0-or-later

//! Session specification: what a terminal pane runs (local shell/profile/SSH).

mod model;
mod naming;

pub use model::{MAX_NAME_BYTES, MAX_PROGRAM_BYTES, PaneSpec, SessionKind};
