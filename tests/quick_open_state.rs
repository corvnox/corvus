// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::model::sidebar::SidebarModel;
use corvus::model::workspace::Workspace;
use corvus::state::{self, PersistedState};
use support::Sandbox;

#[test]
fn recent_palette_actions_roundtrip_through_state_file() {
    let sandbox = Sandbox::new("quick-open-state");
    let workspace = Workspace::new();
    let sidebar = SidebarModel::default();
    let mut recent = vec!["cmd:NewTab".to_owned(), "ssh:prod".to_owned()];
    recent.push("x".repeat(200));
    let state = state::snapshot_complete(
        &workspace,
        &sidebar,
        Some((1280, 800)),
        Vec::new(),
        recent.clone(),
    );
    assert_eq!(state.recent_actions, recent);
    let path = sandbox.path("state.toml");
    state::save(&path, &state).expect("save");
    let loaded = state::load(&path).expect("load").expect("present");
    let decoded = state::decode(loaded).expect("decode");
    assert_eq!(decoded.recent_actions, recent[..2]);
}

#[test]
fn invalid_recent_actions_are_filtered_and_bounded() {
    let mut state = PersistedState {
        recent_actions: vec![
            "cmd:Quit".to_owned(),
            "bad\nkey".to_owned(),
            String::new(),
            "y".repeat(300),
        ],
        ..PersistedState::default()
    };
    for _ in 0..40 {
        state.recent_actions.push("cmd:NewTab".to_owned());
    }
    let decoded = state::decode(state).expect("decode");
    assert!(decoded.recent_actions.len() <= 24);
    assert!(
        decoded
            .recent_actions
            .iter()
            .all(|item| item == "cmd:Quit" || item == "cmd:NewTab")
    );
}
