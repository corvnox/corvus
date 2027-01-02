// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke-mode paint verification: fails when chrome or panes are not painted.

mod cursor;
mod report;
mod rows;
mod setup;
mod setup_panels;
mod verify;
mod verify_metrics;
mod verify_ok;

pub use report::SmokeReport;
pub(crate) use setup::setup_smoke;
pub use verify::verify_painted;
