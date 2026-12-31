// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane specification and runtime status models.

mod spec;
mod status;

pub use spec::{MAX_NAME_BYTES, MAX_PROGRAM_BYTES, PaneSpec, SessionKind};
pub use status::PaneStatus;
