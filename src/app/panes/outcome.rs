// SPDX-License-Identifier: GPL-3.0-or-later

//! Applying pump outcomes to pane cwd, tab titles, attention and progress.

use std::path::PathBuf;

use crate::model::ids::PaneId;
use crate::terminal::PumpOutcome;

use super::super::state::CorvusApp;

pub(super) fn apply_pump_outcome(app: &mut CorvusApp, pane: PaneId, outcome: PumpOutcome) {
    if outcome.dirty {
        app.dirty = true;
    }
    if let Some(cwd) = outcome.cwd
        && let Some(runtime) = app.runtimes.get_mut(&pane)
    {
        runtime.cwd = Some(PathBuf::from(cwd));
    }
    let Some(tab_id) = app.workspace.tab_of_pane(pane) else {
        return;
    };
    let active = app.workspace.active_tab_id() == Some(tab_id);
    if let Some(tab) = app.workspace.tab_mut(tab_id) {
        if let Some(title) = outcome.title {
            tab.set_terminal_title(&title);
            app.dirty = true;
        }
        if let Some((state, percent)) = outcome.progress {
            tab.set_progress(state, percent);
            app.dirty = true;
        }
        if outcome.attention {
            tab.attention = true;
            app.dirty = true;
        }
    }
    if outcome.attention && !active {
        app.notice = Some(String::from("nueva actividad en una pestana"));
    }
    if let Some(code) = outcome.exit {
        app.notice = Some(match code {
            Some(code) => format!("sesion finalizada (codigo {code})"),
            None => String::from("sesion finalizada"),
        });
        app.dirty = true;
    }
}
