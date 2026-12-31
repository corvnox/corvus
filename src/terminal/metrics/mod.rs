// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal cell metrics, glyph source and renderer options from Corvus config.

mod model;
mod options;

pub use model::TerminalMetrics;
pub use options::{cursor_animates, render_options};
