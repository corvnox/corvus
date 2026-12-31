// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded PTY pumping, graphics events and status transitions.

use corvnox_kernel::CoreEvent;

use crate::error::CorvusError;
use crate::model::pane::PaneStatus;

use super::super::graphics::handle_kernel_event;
use super::events::apply_event;
use super::model::PaneRuntime;
use super::outcome::PumpOutcome;

impl PaneRuntime {
    /// Pumps one bounded pass of PTY output and kernel events.
    pub fn pump(&mut self) -> Result<PumpOutcome, CorvusError> {
        let report = {
            let Some(session) = &mut self.session else {
                return Ok(PumpOutcome::default());
            };
            session
                .pump()
                .map_err(|error| CorvusError::Session(error.to_string()))?
        };
        let events = {
            let Some(session) = &mut self.session else {
                return Ok(PumpOutcome::default());
            };
            session.pane_mut().take_events()
        };
        let mut outcome = PumpOutcome {
            dirty: report.output_bytes > 0,
            ..PumpOutcome::default()
        };
        let mut replies = Vec::new();
        for event in events {
            match event {
                CoreEvent::Graphics(event) => {
                    let was_clear = matches!(event, corvnox_kernel::GraphicsEvent::Clear);
                    let handled = handle_kernel_event(
                        &mut self.graphics,
                        event,
                        self.cell_width,
                        self.cell_height,
                    );
                    if handled.changed {
                        outcome.dirty = true;
                        self.surface_dirty = true;
                    }
                    replies.extend(handled.replies);
                    if was_clear {
                        self.scroll_offset = 0;
                    }
                }
                CoreEvent::Scroll { delta_rows } => {
                    if self.graphics.scroll(delta_rows) {
                        outcome.dirty = true;
                        self.surface_dirty = true;
                    }
                }
                other => apply_event(&mut outcome, other),
            }
        }
        if !replies.is_empty()
            && let Some(session) = &mut self.session
        {
            for reply in replies {
                session
                    .send_protocol_reply(&reply)
                    .map_err(|error| CorvusError::Session(error.to_string()))?;
            }
        }
        if let Some(exit) = report.exit.or_else(|| {
            self.session
                .as_ref()
                .and_then(|session| session.pane().exit_info())
        }) {
            self.status = PaneStatus::Exited(exit.code);
            outcome.exit = Some(exit.code);
            outcome.dirty = true;
        } else if report.eof {
            self.status = PaneStatus::Exited(None);
            outcome.exit = Some(None);
        }
        if outcome.dirty {
            self.surface_dirty = true;
        }
        Ok(outcome)
    }
}
