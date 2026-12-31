// SPDX-License-Identifier: GPL-3.0-or-later

//! Pumping all live panes and applying outcomes to tab metadata.

use crate::terminal::PumpOutcome;

use super::super::state::CorvusApp;

impl CorvusApp {
    /// Pumps every live pane and applies terminal events to tab metadata.
    pub fn pump_all(&mut self) {
        let (cell_width, cell_height) = (
            self.metrics.cell.cell_width(),
            self.metrics.cell.cell_height(),
        );
        let mut outcomes = Vec::new();
        for (pane, runtime) in &mut self.runtimes {
            runtime.set_cell_size(cell_width, cell_height);
            match runtime.pump() {
                Ok(outcome) => {
                    if outcome != PumpOutcome::default() {
                        outcomes.push((*pane, outcome));
                    }
                }
                Err(_error) => outcomes.push((
                    *pane,
                    PumpOutcome {
                        exit: Some(None),
                        ..PumpOutcome::default()
                    },
                )),
            }
        }
        for (pane, outcome) in outcomes {
            super::outcome::apply_pump_outcome(self, pane, outcome);
        }
    }
}
