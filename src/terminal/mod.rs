// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvnox terminal panes: metrics, spawning, runtime, rendering and export.

mod export;
mod graphics;
mod metrics;
mod render;
mod runtime;
mod spawn;

pub use export::{MAX_EXPORT_BYTES, export_text, save_export};
pub use metrics::{TerminalMetrics, cursor_animates, render_options};
pub use runtime::{PaneRuntime, PumpOutcome};
pub use spawn::{SpawnContext, spawn_for};
