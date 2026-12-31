// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::{AppOptions, CorvusApp};
use corvus::model::pane::PaneSpec;
use corvus::model::split::Axis;
use support::Sandbox;

fn app(tag: &str) -> (Sandbox, CorvusApp) {
    let sandbox = Sandbox::new(tag);
    let config = sandbox.path("missing-config.toml");
    let app = CorvusApp::new(&AppOptions {
        smoke: false,
        config: Some(config),
        state: Some(sandbox.path("state.toml")),
        open_dir: None,
    })
    .expect("app");
    (sandbox, app)
}

#[test]
fn saved_layouts_save_restore_delete_and_persist() {
    let (sandbox, mut app) = app("layouts");
    let workspace = app.workspace.active_space.expect("workspace");
    let spec = PaneSpec::local(std::env::temp_dir().into());
    app.split_active(Axis::Columns, spec.clone());
    let before_tabs = app.workspace.tabs().len();
    let before_panes = app.workspace.pane_count();
    assert!(app.save_workspace_layout(workspace, "Dev"));
    assert_eq!(app.layouts.len(), 1);
    let tab = app.workspace.tabs()[0].id;
    app.close_tab(tab);
    let _ = app.workspace.add_tab(spec.clone(), "Other", None);
    assert!(app.restore_workspace_layout(workspace, "Dev"));
    assert_eq!(app.workspace.tabs().len(), before_tabs);
    assert_eq!(app.workspace.pane_count(), before_panes);
    app.persist();
    let state = std::fs::read_to_string(sandbox.path("state.toml")).expect("state");
    assert!(state.contains("layouts"));
    let config = sandbox.path("missing-config.toml");
    let restored = CorvusApp::new(&AppOptions {
        smoke: false,
        config: Some(config),
        state: Some(sandbox.path("state.toml")),
        open_dir: None,
    })
    .expect("restored");
    assert_eq!(restored.layouts.len(), 1);
    assert_eq!(restored.layouts[0].name, "Dev");
    assert!(app.delete_workspace_layout(workspace, "Dev"));
    assert!(app.layouts.is_empty());
    assert!(!app.restore_workspace_layout(workspace, "missing"));
}
