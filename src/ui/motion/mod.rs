// SPDX-License-Identifier: GPL-3.0-or-later

//! Short ease-out motion helpers honoring reduced motion.

mod phase;
#[cfg(test)]
mod tests;

pub use phase::{
    CHEVRON_MS, FEEDBACK_MS, HOVER_MS, OVERLAY_MS, ease_out, phase, reduced, toggle_phase,
};
