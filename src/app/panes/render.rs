// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout resizing and dirty terminal surface rendering.

use crate::error::CorvusError;
use crate::terminal::cursor_animates;

use super::super::state::CorvusApp;

impl CorvusApp {
    /// Resizes pane PTYs and renders dirty surfaces for the active tab.
    pub fn sync_and_render_panes(&mut self, width: u32, height: u32) -> Result<(), CorvusError> {
        let regions = self.regions(width, height);
        let layout = self.active_split_layout(regions.panes);
        for slot in &layout.slots {
            let inner = self.pane_inner(slot.rect);
            let (cols, rows) = self.slot_grid(inner);
            if let Some(runtime) = self.runtimes.get_mut(&slot.pane) {
                let changed = runtime.cols != cols.max(1) || runtime.rows != rows.max(1);
                runtime.resize(cols, rows)?;
                if changed && let Some(state) = self.text.panes.get_mut(&slot.pane) {
                    state.search.invalidate();
                }
            }
        }
        self.rendered_panes.clear();
        let theme = self.display_theme().render_theme();
        let animate = cursor_animates(&self.config);
        let phase = cursor_phase(
            self.started.elapsed().as_millis() as u64,
            self.config.cursor.blink_period_ms,
            animate,
        );
        let active_pane = self.workspace.active().map(|tab| tab.active_pane);
        let mut rendered_now = Vec::new();
        for slot in &layout.slots {
            let Some(runtime) = self.runtimes.get_mut(&slot.pane) else {
                continue;
            };
            let active = Some(slot.pane) == active_pane;
            let needs = runtime.surface_dirty || runtime.surface.is_none() || (animate && active);
            if needs {
                runtime.render(&mut self.metrics, theme, phase)?;
                rendered_now.push(slot.pane);
            }
        }
        for pane in rendered_now {
            self.rendered_panes.insert(pane);
        }
        Ok(())
    }
}

fn cursor_phase(elapsed_ms: u64, period_ms: u32, active: bool) -> f32 {
    if !active || period_ms == 0 {
        return 0.0;
    }
    (elapsed_ms % u64::from(period_ms)) as f32 / period_ms as f32
}
