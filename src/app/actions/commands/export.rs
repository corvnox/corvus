// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollback export action writing an XDG state text file.

use crate::app::state::CorvusApp;
use crate::i18n::keys;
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
        app.notice = Some(app.tr(keys::notice::NOTICE_NO_SESSION).to_owned());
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
            let suffix = if truncated {
                app.tr(keys::notice::NOTICE_EXPORT_TRUNCATED).to_owned()
            } else {
                String::new()
            };
            let path = file.display().to_string();
            app.notice = Some(app.trf(
                keys::notice::NOTICE_EXPORTED,
                &[("truncated", &suffix), ("path", &path)],
            ));
        }
        Err(error) => {
            app.notice = Some(app.trf(
                keys::notice::NOTICE_EXPORT_FAILED,
                &[("error", &error.to_string())],
            ))
        }
    }
    app.dirty = true;
}
