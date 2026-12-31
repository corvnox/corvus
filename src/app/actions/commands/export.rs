// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollback export action writing an XDG state text file.

use crate::app::state::CorvusApp;
use crate::terminal::{export_text, save_export};

/// Exports the active pane scrollback to an XDG state export file.
pub(super) fn export_active_scrollback(app: &mut CorvusApp) {
    let Some(tab) = app.workspace.active() else {
        return;
    };
    let tab_id = tab.id;
    let pane = tab.active_pane;
    let Some(runtime) = app.runtimes.get(&pane) else {
        return;
    };
    let Some(session) = &runtime.session else {
        app.notice = Some(String::from("no hay sesion activa para exportar"));
        return;
    };
    let (text, truncated) = export_text(session.pane());
    let dir = app
        .state_path
        .parent()
        .map(|parent| parent.join("exports"))
        .unwrap_or_else(|| std::env::temp_dir().join("corvus-exports"));
    let file = dir.join(format!("session-{}-{}.txt", tab_id.get(), pane.get()));
    match save_export(&file, &text) {
        Ok(()) => {
            app.notice = Some(format!(
                "scrollback exportado{}: {}",
                if truncated { " (truncado)" } else { "" },
                file.display()
            ));
        }
        Err(error) => app.notice = Some(format!("export fallo: {error}")),
    }
    app.dirty = true;
}
