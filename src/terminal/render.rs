// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane surface rendering through the shared Corvnox software renderer.

use corvnox_render::{KernelView, Theme};

use crate::error::CorvusError;

use super::graphics::image_layers;
use super::metrics::TerminalMetrics;
use super::runtime::PaneRuntime;

impl PaneRuntime {
    /// Renders the terminal screen into the cached surface when needed.
    pub fn render(
        &mut self,
        metrics: &mut TerminalMetrics,
        theme: Theme,
        cursor_phase: f32,
    ) -> Result<(), CorvusError> {
        self.set_cell_size(metrics.cell.cell_width(), metrics.cell.cell_height());
        let Some(session) = &self.session else {
            self.surface = None;
            self.surface_dirty = false;
            return Ok(());
        };
        let screen = session.pane().terminal().screen();
        let max_scroll = screen.scrollback_len();
        self.scroll_offset = self.scroll_offset.min(max_scroll);
        let view = KernelView::from_terminal(session.pane().terminal())
            .with_scroll_offset(self.scroll_offset);
        let layers = image_layers(&self.graphics, metrics.cell, self.scroll_offset);
        let renderer = metrics.renderer;
        let result = match metrics.glyphs.as_mut() {
            Some(glyphs) => renderer.render_frame_with_glyphs_animated(
                &view,
                theme,
                glyphs,
                &layers,
                cursor_phase,
            ),
            None => renderer.render_frame_animated(&view, theme, &layers, cursor_phase),
        };
        let surface = result.map_err(|error| CorvusError::Render(error.to_string()))?;
        self.surface = Some(surface);
        self.surface_dirty = false;
        Ok(())
    }

    /// Adjusts the scrollback viewport offset by signed lines.
    pub fn scroll_lines(&mut self, delta: i32) {
        let Some(session) = &self.session else {
            return;
        };
        let max_scroll = session.pane().terminal().screen().scrollback_len();
        let current = self.scroll_offset as i64;
        let next = (current - i64::from(delta)).clamp(0, max_scroll as i64);
        if next as usize != self.scroll_offset {
            self.scroll_offset = next as usize;
            self.surface_dirty = true;
        }
    }
}
