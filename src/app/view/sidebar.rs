// SPDX-License-Identifier: GPL-3.0-or-later

//! Building sidebar open-session rows from workspace runtimes.

use crate::model::pane::{PaneSpec, PaneStatus};

use crate::ui::model::SessionRow;

use super::super::state::CorvusApp;

pub(super) fn session_rows(app: &CorvusApp) -> Vec<SessionRow> {
    let mut rows = Vec::new();
    for tab in &app.workspace.tabs {
        let active_tab = app.workspace.active_tab == Some(tab.id);
        for pane in tab.panes() {
            let Some(spec) = app.workspace.spec(pane) else {
                continue;
            };
            let status = app
                .runtimes
                .get(&pane)
                .map(|rt| rt.status)
                .unwrap_or(PaneStatus::Pending);
            let detail = format!("{} · {}", PaneSpec::label(spec), status.label());
            rows.push(SessionRow {
                tab: tab.id,
                pane,
                label: tab.title.clone(),
                detail,
                active: active_tab && tab.active_pane == pane,
            });
        }
    }
    rows.truncate(64);
    rows
}
