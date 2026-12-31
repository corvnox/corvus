// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::{AppOptions, CorvusApp};
use corvus::model::sidebar::SidebarItem;
use corvus::ui::model::{SidebarRowKind, SidebarView};
use support::Sandbox;

fn smoke_app(tag: &str) -> (Sandbox, CorvusApp) {
    let sandbox = Sandbox::new(tag);
    let config = sandbox.path("missing-config.toml");
    let app = CorvusApp::new(&AppOptions {
        smoke: true,
        config: Some(config),
        ..AppOptions::default()
    })
    .expect("app");
    (sandbox, app)
}

fn rows(view: &SidebarView) -> (usize, usize, usize) {
    let workspaces = view
        .rows
        .iter()
        .filter(|row| matches!(row.kind, SidebarRowKind::Workspace(_)))
        .count();
    let terminals = view
        .rows
        .iter()
        .filter(|row| matches!(row.kind, SidebarRowKind::Terminal(_)))
        .count();
    let empty = view
        .rows
        .iter()
        .filter(|row| matches!(row.kind, SidebarRowKind::Empty { .. }))
        .count();
    (workspaces, terminals, empty)
}

#[test]
fn sidebar_tree_filters_collapses_and_keeps_empty_workspace_row() {
    let (_sandbox, mut app) = smoke_app("sidebar-tree");
    let model = app.build_chrome_model(1280, 800);
    let (ws, terms, empty) = rows(&model.sidebar);
    assert_eq!((ws, terms, empty), (2, 3, 0));
    let first = app.workspace.spaces[0].id;
    app.sidebar.set_workspace_collapsed(first, true);
    let model = app.build_chrome_model(1280, 800);
    let first_expanded = model.sidebar.rows.iter().any(|row| {
        matches!(&row.kind, SidebarRowKind::Workspace(data) if data.workspace == first && data.expanded)
    });
    assert!(!first_expanded);
    app.sidebar.set_query("Edge");
    let model = app.build_chrome_model(1280, 800);
    let (ws, terms, _) = rows(&model.sidebar);
    assert_eq!((ws, terms), (1, 1));
    app.sidebar.set_query("");
    let model = app.build_chrome_model(1280, 800);
    let workspace_collapsed = app.sidebar.collapsed_workspaces.contains(&first);
    assert!(workspace_collapsed);
    assert!(model.sidebar.model.collapsed_workspaces.contains(&first));

    app.sidebar.set_workspace_collapsed(first, false);
    let tabs: Vec<_> = app.workspace.spaces[0]
        .tabs
        .iter()
        .map(|tab| tab.id)
        .collect();
    for tab in tabs {
        app.close_tab(tab);
    }
    let model = app.build_chrome_model(1280, 800);
    let (_, _, empty) = rows(&model.sidebar);
    assert_eq!(empty, 1);
    assert!(app.workspace.spaces.iter().any(|space| space.id == first));
    app.start_inline_rename(&SidebarItem::Workspace(app.workspace.spaces[0].id));
    let model = app.build_chrome_model(1280, 800);
    assert!(model.sidebar.inline_rename.is_some());
}
