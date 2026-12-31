// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-pane runtime: live SessionBridge, status, events and input forwarding.

mod events;
mod input;
mod lifecycle;
mod model;
mod outcome;
mod pump;

pub use model::PaneRuntime;
pub use outcome::PumpOutcome;
