// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use support::{center, drag, smoke_app_painted as make_app};

#[test]
fn workspace_and_tab_reorder_drag_updates_order() {
    let (_sandbox, mut app) = make_app("drag-reorder");
    let original: Vec<_> = app.workspace.spaces.iter().map(|s| s.id).collect();
    let (target, source) = (app.hit.workspaces[0].rect, app.hit.workspaces[1].rect);
    drag(
        &mut app,
        center(source),
        (target.x as f64 + 2.0, center(target).1),
    );
    let reordered: Vec<_> = app.workspace.spaces.iter().map(|s| s.id).collect();
    assert_eq!(reordered, vec![original[1], original[0]]);
    let ws1 = app.workspace.active_space.expect("ws1");
    let tabs: Vec<_> = app
        .workspace
        .space(ws1)
        .expect("ws")
        .tabs
        .iter()
        .map(|t| t.id)
        .collect();
    let (first, second) = (app.hit.tabs[0].rect, app.hit.tabs[1].rect);
    drag(
        &mut app,
        center(first),
        (second.right() as f64 - 2.0, center(second).1),
    );
    let after: Vec<_> = app
        .workspace
        .space(ws1)
        .expect("ws")
        .tabs
        .iter()
        .map(|t| t.id)
        .collect();
    assert_eq!(after, vec![tabs[1], tabs[0]]);
}

#[test]
fn tab_move_between_workspaces_and_into_split_keeps_pty() {
    let (_s, mut app) = make_app("drag-move");
    let tab = app.workspace.tabs()[1].id;
    let pane = app.workspace.tab(tab).expect("tab").active_pane;
    assert!(
        app.runtimes
            .get(&pane)
            .is_some_and(|rt| rt.session.is_some())
    );
    let (tab_rect, ws2) = (app.hit.tabs[1].rect, app.hit.workspaces[1].rect);
    drag(&mut app, center(tab_rect), center(ws2));
    assert!(app.workspace.tab(tab).is_some());
    assert!(
        app.runtimes
            .get(&pane)
            .is_some_and(|rt| rt.session.is_some())
    );
    let ws2_id = app.workspace.active_space.expect("active");
    assert_eq!(app.workspace.space(ws2_id).map_or(0, |s| s.tabs.len()), 2);
    let (_s2, mut app) = make_app("drag-split");
    let source_tab = app.workspace.tabs()[1].id;
    let source_pane = app.workspace.tab(source_tab).expect("tab").active_pane;
    let (source_rect, pane_rect) = (app.hit.tabs[1].rect, app.hit.panes[1].0);
    drag(
        &mut app,
        center(source_rect),
        (pane_rect.right() as f64 - 4.0, center(pane_rect).1),
    );
    assert!(app.workspace.tab(source_tab).is_none());
    assert!(app.workspace.tab_of_pane(source_pane).is_some());
    assert!(
        app.runtimes
            .get(&source_pane)
            .is_some_and(|rt| rt.session.is_some())
    );
    assert_eq!(app.workspace.active().map_or(0, |tab| tab.panes().len()), 3);
}

#[test]
fn drag_cancel_and_external_sidebar_drop() {
    let (sandbox, mut app) = make_app("drag-cancel");
    let before: Vec<_> = app.workspace.tabs().iter().map(|t| t.id).collect();
    let tab_rect = app.hit.tabs[0].rect;
    drag(&mut app, center(tab_rect), (1270.0, 790.0));
    let after: Vec<_> = app.workspace.tabs().iter().map(|t| t.id).collect();
    assert_eq!(before, after);
    let folder = sandbox.path("drop");
    std::fs::create_dir_all(&folder).expect("folder");
    app.drop_external_path(folder.clone(), (10.0, 200.0));
    let canonical = std::fs::canonicalize(&folder).expect("canon");
    assert!(app.sidebar.favorites.contains(&canonical));
}
