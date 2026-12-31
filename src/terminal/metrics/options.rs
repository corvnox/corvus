// SPDX-License-Identifier: GPL-3.0-or-later

//! Renderer options and cursor animation activation from config.

use corvnox_render::{CursorBlink, RenderOptions};

use crate::config::{CorvusConfig, CursorStyle};

/// Maps cursor style + motion policy to renderer blink options.
#[must_use]
pub fn render_options(config: &CorvusConfig) -> RenderOptions {
    let reduced = config.motion.respect_reduced_motion && config.motion.reduced;
    let cursor_blink = if !config.cursor.blink || reduced {
        CursorBlink::Steady
    } else {
        match config.cursor.style {
            CursorStyle::Compress => CursorBlink::Compress,
            CursorStyle::Blink => CursorBlink::Blink,
            CursorStyle::Steady => CursorBlink::Steady,
            CursorStyle::Expand => CursorBlink::Expand,
        }
    };
    RenderOptions {
        prefer_font: true,
        box_drawing: true,
        block_elements: true,
        braille: true,
        cursor_blink,
    }
}

/// Whether cursor animation should schedule ~30fps redraws.
#[must_use]
pub fn cursor_animates(config: &CorvusConfig) -> bool {
    let reduced = config.motion.respect_reduced_motion && config.motion.reduced;
    config.cursor.blink && !reduced && !matches!(config.cursor.style, CursorStyle::Steady)
}
