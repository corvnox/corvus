// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::ui::a11y::{A11yRole, A11yTree};
use corvus::ui::paint::{Painted, paint};
use support::smoke_app_painted as make_app;

fn tree_of(app: &corvus::app::CorvusApp) -> A11yTree {
    app.accessibility_tree()
}

#[test]
fn semantic_tree_has_roles_expanded_selected_and_names() {
    let (_sandbox, mut app) = make_app("a11y-tree");
    let tree = tree_of(&app);
    assert_eq!(tree.count(A11yRole::Window), 1);
    assert_eq!(tree.count(A11yRole::Tree), 1);
    assert!(tree.count(A11yRole::TreeItem) >= 5);
    assert_eq!(tree.count(A11yRole::TabList), 2);
    assert!(tree.count(A11yRole::Tab) >= 4);
    assert_eq!(tree.count(A11yRole::TabPanel), 1);
    assert!(tree.count(A11yRole::Terminal) >= 2);
    assert_eq!(tree.count(A11yRole::Status), 1);
    let ws = tree
        .nodes
        .iter()
        .find(|node| node.id == "workspace-row-1")
        .expect("workspace row");
    assert_eq!(ws.role, A11yRole::TreeItem);
    assert_eq!(ws.expanded, Some(true));
    assert!(ws.selected);
    assert!(!ws.name.is_empty());
    let close_nodes: Vec<_> = tree
        .nodes
        .iter()
        .filter(|node| node.id.starts_with("close-workspace-") || node.id.starts_with("close-tab-"))
        .collect();
    assert!(close_nodes.len() >= 4);
    assert!(close_nodes.iter().all(|node| node.name.contains("Close")));
    let first = app.workspace.spaces[0].id;
    app.sidebar.set_workspace_collapsed(first, true);
    let collapsed = tree_of(&app);
    let ws = collapsed
        .nodes
        .iter()
        .find(|node| node.id == format!("workspace-row-{}", first.get()))
        .expect("collapsed row");
    assert_eq!(ws.expanded, Some(false));
}

#[test]
fn overlays_expose_dialog_menu_and_notice_nodes() {
    let (_sandbox, mut app) = make_app("a11y-overlays");
    app.open_palette();
    let tree = tree_of(&app);
    assert!(
        tree.nodes
            .iter()
            .any(|node| node.role == A11yRole::Dialog && node.name == "Command palette")
    );
    app.palette = None;
    app.open_context_at(40, 120);
    let tree = tree_of(&app);
    assert!(tree.count(A11yRole::Menu) == 1);
    assert!(tree.count(A11yRole::MenuItem) >= 1);
    app.context = None;
    app.notice = Some(String::from("hello"));
    let tree = tree_of(&app);
    assert!(
        tree.nodes
            .iter()
            .any(|node| node.role == A11yRole::Text && node.name == "hello")
    );
}

#[test]
fn motion_and_focus_snapshot_restore_on_overlay_close() {
    let (_sandbox, mut app) = make_app("a11y-focus");
    app.search_focused = true;
    app.open_palette();
    app.sync_motion();
    assert!(!app.search_focused);
    assert!(app.is_animating() || app.motion_reduced());
    app.palette = None;
    app.sync_motion();
    assert!(app.search_focused);
    app.config.motion.reduced = true;
    app.sync_motion();
    let model = app.build_chrome_model(1280, 800);
    assert_eq!(model.motion.overlay, 1.0);
    let Painted { .. } = paint(&model, &mut app.fonts);
}
