// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared terminal metrics, glyph source and software renderer container.

use corvnox_render::{CellMetrics, SoftwareRenderer};
use window::fonts_bridge::WindowGlyphs;

use crate::config::CorvusConfig;

use super::options::render_options;

/// Shared terminal rendering metrics and glyph source for all panes.
pub struct TerminalMetrics {
    /// Cell metrics used for pane sizing and mouse mapping.
    pub cell: CellMetrics,
    /// Optional system glyph source for terminal cells.
    pub glyphs: Option<WindowGlyphs>,
    /// Software renderer configured from Corvus config.
    pub renderer: SoftwareRenderer,
}

impl TerminalMetrics {
    /// Builds metrics, glyphs and renderer for the config and DPI scale.
    #[must_use]
    pub fn from_config(config: &CorvusConfig, scale: f64) -> Self {
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let padding = (f64::from(config.font.padding) * scale).round().max(0.0) as u32;
        let font_px = (f64::from(config.font.size) * scale)
            .round()
            .clamp(1.0, 256.0) as f32;
        let glyphs = load_glyphs(&config.font, font_px);
        let cell = metrics_from(glyphs.as_ref(), padding, scale);
        let options = render_options(config);
        Self {
            cell,
            glyphs,
            renderer: SoftwareRenderer::with_options(cell, options),
        }
    }

    /// Applies updated renderer options (cursor style, sprites).
    pub fn set_options(&mut self, config: &CorvusConfig) {
        self.renderer.set_options(render_options(config));
    }

    /// Padding in physical pixels.
    #[must_use]
    pub const fn padding(&self) -> u32 {
        self.cell.padding()
    }
}

fn metrics_from(glyphs: Option<&WindowGlyphs>, padding: u32, scale: f64) -> CellMetrics {
    if let Some(glyphs) = glyphs {
        let (width, height) = glyphs.cell_metrics();
        if let Ok(metrics) = CellMetrics::new(width.max(1), height.max(1), padding) {
            return metrics;
        }
    }
    let px = |logical: u32| -> u32 { ((f64::from(logical) * scale).round().max(1.0)) as u32 };
    CellMetrics::new(px(8), px(16), padding).unwrap_or(CellMetrics::DEFAULT)
}

fn load_glyphs(font: &crate::config::FontConfig, px_size: f32) -> Option<WindowGlyphs> {
    let from_path = font
        .path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .and_then(|path| WindowGlyphs::from_path(std::path::Path::new(path), px_size));
    if from_path.is_some() {
        return from_path;
    }
    let from_family = font
        .family
        .as_deref()
        .map(str::trim)
        .filter(|family| !family.is_empty())
        .and_then(|family| WindowGlyphs::from_family(family, px_size));
    from_family.or_else(|| WindowGlyphs::system(px_size))
}
