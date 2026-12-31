// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame rendering: chrome paint, terminal surfaces, smoke verification and present.

use crate::app::smoke::verify_painted;
use crate::error::CorvusError;
use crate::ui::paint::{Painted, paint};

use super::state::Application;

impl Application {
    pub(super) fn render(&mut self) -> Result<(), CorvusError> {
        let Some(window) = self.window.clone() else {
            return Ok(());
        };
        if self.gpu.is_none() {
            return Ok(());
        }
        let size = window.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(());
        }
        let app = &mut self.app;
        app.size = (size.width, size.height);
        app.pump_all();
        app.sync_motion();
        let model = app.build_chrome_model(size.width, size.height);
        let Painted { canvas, hit } = paint(&model, &mut app.fonts);
        app.hit = hit;
        app.chrome_canvas = Some(canvas);
        app.sync_and_render_panes(size.width, size.height)?;
        if app.smoke {
            let canvas = app
                .chrome_canvas
                .as_ref()
                .ok_or_else(|| CorvusError::Render("missing chrome canvas".into()))?;
            let report = verify_painted(app, canvas, &app.hit)?;
            app.last_smoke = Some(report);
        }
        let gpu = self
            .gpu
            .as_mut()
            .ok_or_else(|| CorvusError::Render("missing GPU presenter".into()))?;
        gpu.set_background_color(app.theme.background);
        let opacity = crate::platform::effective_opacity(app.theme);
        gpu.set_background_opacity(opacity);
        gpu.set_opacity(opacity);
        let views = app.build_views(size.width, size.height);
        gpu.present_views(&views)
            .map_err(|error| CorvusError::Render(error.to_string()))?;
        app.frames = app.frames.saturating_add(1);
        app.dirty = false;
        if app.smoke && app.frames >= 2 && !app.smoke_reported {
            if let Some(report) = app.last_smoke {
                println!(
                    "CORVUS_SMOKE_OK frames={} workspaces={} tabs={} panes={} surfaces={} sidebar_px={} tab_px={} term_tab_px={} divider_px={} sidebar_ws={} sidebar_terms={} drop_px={}",
                    app.frames,
                    report.workspaces,
                    report.tabs,
                    report.panes,
                    report.surfaces,
                    report.sidebar_pixels,
                    report.tab_pixels,
                    report.terminal_tab_pixels,
                    report.divider_pixels,
                    report.sidebar_workspaces,
                    report.sidebar_terminals,
                    report.drop_pixels
                );
            }
            app.smoke_reported = true;
            app.should_exit = true;
        }
        let icon = super::cursor::cursor_for(&self.app);
        if self.cursor != Some(icon) {
            if let Some(window) = &self.window {
                window.set_cursor(icon);
            }
            self.cursor = Some(icon);
        }
        Ok(())
    }
}
