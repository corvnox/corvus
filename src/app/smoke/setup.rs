// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke-mode workspace setup with real panes and overlays.

use std::path::PathBuf;

use crate::app::state::CorvusApp;
use crate::model::pane::PaneSpec;
use crate::model::split::Axis;

use super::setup_panels::setup_overlays;

pub(crate) fn setup_smoke(app: &mut CorvusApp) {
    let temp = std::env::temp_dir();
    let _ = app.sidebar.add_favorite(&temp);
    app.sidebar.add_recent(&temp);
    let mut spec = PaneSpec::local(Some(temp.clone()));
    spec.program = Some(String::from("/bin/sh"));
    let first = app.workspace.add_space("Workspace 1", None);
    let mut smoke_target = None;
    if let Some((tab, pane)) = app.workspace.add_tab(spec.clone(), "Corvus", None) {
        smoke_target = Some((tab, pane));
        app.spawn_runtime(pane, &spec);
        let _ = app.workspace.split_pane(
            tab,
            pane,
            Axis::Columns,
            spec.clone(),
            app.config.layout.max_panes,
        );
        let panes = app
            .workspace
            .tab(tab)
            .map(|tab| tab.panes())
            .unwrap_or_default();
        for pane in panes {
            if !app.runtimes.contains_key(&pane) {
                app.spawn_runtime(pane, &spec);
            }
        }
        if let Some((_, second_pane)) = app.workspace.add_tab(spec.clone(), "Shell", None) {
            app.spawn_runtime(second_pane, &spec);
        }
        let _ = app.workspace.focus_tab(tab);
    }
    let _ = app
        .workspace
        .add_space("Workspace 2", Some(String::from("#7aa2f7")));
    if let Some((_, pane)) = app.workspace.add_tab(spec.clone(), "Edge", None) {
        app.spawn_runtime(pane, &spec);
    }
    if let Some(id) = first {
        app.workspace.focus_space(id);
    }
    setup_overlays(app, &temp, smoke_target);
    let _ = PathBuf::new();
    app.dirty = true;
}
