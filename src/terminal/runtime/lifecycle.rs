// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane runtime attach, zoom, cell metrics and PTY resize.

use window::session_bridge::SessionBridge;

use crate::error::CorvusError;
use crate::model::pane::PaneStatus;

use super::model::PaneRuntime;

impl PaneRuntime {
    /// Replaces the pending session with a live one after confirmation.
    pub fn attach(&mut self, session: SessionBridge, cols: u16, rows: u16) {
        self.session = Some(session);
        self.status = PaneStatus::Running;
        self.cols = cols.max(1);
        self.rows = rows.max(1);
        self.surface_dirty = true;
    }

    /// Updates the cell size used for future graphics placements.
    pub(crate) fn set_cell_size(&mut self, width: u32, height: u32) {
        self.cell_width = width.max(1);
        self.cell_height = height.max(1);
    }

    /// Resizes the live PTY when grid dimensions change.
    pub fn resize(&mut self, cols: u16, rows: u16) -> Result<(), CorvusError> {
        let cols = cols.max(1);
        let rows = rows.max(1);
        if cols == self.cols && rows == self.rows {
            return Ok(());
        }
        if let Some(session) = &mut self.session {
            session
                .resize(cols, rows)
                .map_err(|error| CorvusError::Session(error.to_string()))?;
        }
        self.cols = cols;
        self.rows = rows;
        self.surface_dirty = true;
        Ok(())
    }

    /// Whether this pane has a live session.
    #[must_use]
    pub const fn is_live(&self) -> bool {
        self.session.is_some()
    }
}
