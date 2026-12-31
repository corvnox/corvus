// SPDX-License-Identifier: GPL-3.0-or-later

use crate::model::pane::PaneSpec;
use crate::model::sidebar::SidebarModel;
use crate::model::split::Axis;
use crate::model::workspace::Workspace;

use super::*;

#[test]
fn workspace_roundtrips_through_snapshot_and_decode() {
    let mut workspace = Workspace::new();
    let (tab, pane) = workspace
        .add_tab(PaneSpec::local(Some("/tmp".into())), "Work", None)
        .expect("tab");
    let second = workspace
        .split_pane(tab, pane, Axis::Columns, PaneSpec::ssh("prod".into()), 8)
        .expect("split");
    let mut sidebar = SidebarModel::default();
    sidebar.add_favorite(std::path::Path::new("/home"));
    sidebar.add_recent(std::path::Path::new("/tmp"));
    sidebar.visible = false;
    let snapshot = snapshot(&workspace, &sidebar);
    let restored = decode(snapshot).expect("decode");
    assert_eq!(restored.workspace.tabs().len(), 1);
    assert_eq!(restored.workspace.pane_count(), 2);
    assert_eq!(
        restored.workspace.spec(second).map(|s| s.kind),
        Some(crate::model::pane::SessionKind::Ssh)
    );
    assert_eq!(restored.sidebar.favorites.len(), 1);
    assert!(!restored.sidebar.visible);
}

#[test]
fn corrupt_hostile_and_oversized_state_is_rejected() {
    let state = PersistedState {
        version: 99,
        ..PersistedState::default()
    };
    assert!(decode(state).is_err());

    let text = r#"
version = 1
[[tabs]]
id = 1
title = "bad"
active_pane = 1
panes = [{ id = 1, kind = "local" }]
root = { type = "leaf", pane = 2 }
"#;
    let parsed: PersistedState = toml::from_str(text).expect("parse");
    assert!(decode(parsed).is_err());

    let dir = std::env::temp_dir().join(format!("corvus-state-{}", std::process::id()));
    let path = dir.join("state.toml");
    save(&path, &PersistedState::default()).expect("save");
    let mode = std::os::unix::fs::PermissionsExt::mode(
        &std::fs::metadata(&path).expect("meta").permissions(),
    );
    assert_eq!(mode & 0o777, 0o600);
    let big = format!("# {}", "x".repeat(MAX_STATE_BYTES));
    std::fs::write(&path, big).expect("write big");
    assert_eq!(load(&path), Err(StateError::TooLarge));
    let _ = std::fs::remove_dir_all(&dir);
    let mut w = Workspace::new();
    w.add_tab(PaneSpec::local(None), "t", None);
    assert!(decode(snapshot(&w, &SidebarModel::default())).is_ok());
}
