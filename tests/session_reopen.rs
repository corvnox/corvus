// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::state::{self, PersistedState};
use support::{paint_hit, smoke_app_at};

#[test]
fn window_position_and_default_layout_roundtrip_and_validate() {
    let (_sandbox, mut app) = smoke_app_at("window-pos", 1280, 800);
    app.window_pos = Some((120, 64));
    app.default_layout = Some(String::from("1:Layout 1"));
    app.persist();
    let loaded = state::load(&app.state_path).expect("load").expect("state");
    assert_eq!(loaded.window_x, Some(120));
    assert_eq!(loaded.window_y, Some(64));
    assert_eq!(loaded.default_layout.as_deref(), Some("1:Layout 1"));
    let restored = state::decode(loaded).expect("decode");
    assert_eq!(restored.window_pos, Some((120, 64)));
    assert_eq!(restored.default_layout.as_deref(), Some("1:Layout 1"));

    let bad = PersistedState {
        window_x: Some(999_999),
        window_y: Some(0),
        ..PersistedState::default()
    };
    assert!(state::decode(bad).is_err());
    let bad_default = PersistedState {
        default_layout: Some(String::from("not-a-ref")),
        ..PersistedState::default()
    };
    assert!(
        state::decode(bad_default)
            .expect("decode")
            .default_layout
            .is_none()
    );
}

#[test]
fn closed_tab_and_workspace_can_be_reopened() {
    let (_sandbox, mut app) = smoke_app_at("reopen", 1280, 800);
    app.chrome_drag = None;
    let tabs_before = app.workspace.tabs().len();
    let active_tab = app.workspace.active_tab_id().expect("tab");
    app.close_tab(active_tab);
    assert_eq!(app.workspace.tabs().len(), tabs_before.saturating_sub(1));
    assert!(app.reopen_closed());
    assert_eq!(app.workspace.tabs().len(), tabs_before);

    let spaces_before = app.workspace.spaces.len();
    let active_space = app.workspace.active_space.expect("space");
    app.close_workspace(active_space);
    assert!(app.workspace.spaces.len() < spaces_before.max(1) || spaces_before == 1);
    assert!(app.reopen_closed());
    assert!(!app.workspace.spaces.is_empty());
    paint_hit(&mut app);
}
