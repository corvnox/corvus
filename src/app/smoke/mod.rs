// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke-mode paint verification: fails when chrome or panes are not painted.

mod cursor;
mod report;
mod rows;
mod verify;

pub use report::SmokeReport;
pub use verify::verify_painted;
