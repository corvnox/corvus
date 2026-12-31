// SPDX-License-Identifier: GPL-3.0-or-later

use crate::model::pane::PaneSpec;
use crate::model::sidebar::SidebarModel;
use crate::model::split::Axis;
use crate::model::workspace::Workspace;

use super::*;

#[test]
fn multiple_workspaces_roundtrip_and_v1_migrates() {
    let mut workspace = Workspace::new();
    workspace.add_space("Work", None).expect("work");
    let (tab, pane) = workspace
        .add_tab(PaneSpec::local(Some("/tmp".into())), "Shell", None)
        .expect("shell");
    workspace
        .split_pane(tab, pane, Axis::Rows, PaneSpec::ssh("prod".into()), 8)
        .expect("split");
    let ops = workspace
        .add_space("Ops", Some(String::from("#112233")))
        .expect("ops");
    let (ops_tab, ops_pane) = workspace
        .add_tab(PaneSpec::local(None), "Logs", None)
        .expect("logs");
    assert_eq!(workspace.spaces.len(), 2);
    let snapshot = snapshot(&workspace, &SidebarModel::default());
    assert_eq!(snapshot.workspaces.len(), 2);
    assert!(snapshot.tabs.is_empty());
    let restored = decode(snapshot).expect("decode");
    assert_eq!(restored.workspace.spaces.len(), 2);
    assert_eq!(restored.workspace.active_space, Some(ops));
    assert_eq!(restored.workspace.tab_count(), 2);
    assert_eq!(restored.workspace.pane_count(), 3);
    assert_eq!(restored.workspace.active_tab_id(), Some(ops_tab));
    assert!(restored.workspace.spec(ops_pane).is_some());

    let legacy: PersistedState = toml::from_str(
        r#"
version = 1
active_tab = 1
[[tabs]]
id = 1
title = "Legacy"
active_pane = 1
panes = [{ id = 1, kind = "local" }]
root = { type = "leaf", pane = 1 }
"#,
    )
    .expect("legacy parse");
    let migrated = decode(legacy).expect("legacy decode");
    assert_eq!(migrated.workspace.spaces.len(), 1);
    assert_eq!(migrated.workspace.tabs().len(), 1);
    assert_eq!(migrated.workspace.tabs()[0].title, "Legacy");
}

#[test]
fn collapsed_workspaces_and_sidebar_width_roundtrip_and_validate() {
    let mut workspace = Workspace::new();
    let first = workspace.add_space("Work", None).expect("work");
    let second = workspace.add_space("Ops", None).expect("ops");
    workspace.add_tab(PaneSpec::local(None), "Shell", None);
    let mut sidebar = SidebarModel::default();
    sidebar.set_workspace_collapsed(first, true);
    sidebar.set_sidebar_width(312);
    let snapshot = snapshot(&workspace, &sidebar);
    assert_eq!(snapshot.sidebar_width, Some(312));
    assert_eq!(snapshot.collapsed_workspaces, vec![first.get()]);
    let restored = decode(snapshot).expect("decode");
    assert_eq!(restored.sidebar.sidebar_width, 312);
    assert!(!restored.sidebar.is_workspace_expanded(first));
    assert!(restored.sidebar.is_workspace_expanded(second));

    let bad_width = PersistedState {
        sidebar_width: Some(10),
        ..PersistedState::default()
    };
    assert!(decode(bad_width).is_err());
    let bad_collapse = PersistedState {
        collapsed_workspaces: vec![0],
        ..PersistedState::default()
    };
    assert!(decode(bad_collapse).is_err());
    let windowed = snapshot_with_window(&workspace, &sidebar, Some((1440, 900)));
    let decoded = decode(windowed).expect("window decode");
    assert_eq!(decoded.window_size, Some((1440, 900)));
    let bad_window = PersistedState {
        window_width: Some(10),
        window_height: Some(10),
        ..PersistedState::default()
    };
    assert!(decode(bad_window).is_err());
}
