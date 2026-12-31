// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::{AppOptions, CorvusApp};
use corvus::model::pane::{PaneSpec, PaneStatus};
use corvus::model::sidebar::SidebarModel;
use corvus::model::workspace::Workspace;
use corvus::state;
use support::Sandbox;

fn options(config: std::path::PathBuf, state_path: std::path::PathBuf) -> AppOptions {
    AppOptions {
        smoke: false,
        config: Some(config),
        state: Some(state_path),
        open_dir: None,
    }
}

#[test]
fn local_tab_layout_persists_and_restores_from_separate_state() {
    let sandbox = Sandbox::new("restore-local");
    let folder = sandbox.path("work");
    std::fs::create_dir_all(&folder).expect("folder");
    let config = sandbox.path("missing-config.toml");
    let state_path = sandbox.path("state.toml");
    let canonical = std::fs::canonicalize(&folder).expect("canonical");
    {
        let mut app = CorvusApp::new(&AppOptions {
            open_dir: Some(folder.clone()),
            ..options(config.clone(), state_path.clone())
        })
        .expect("first app");
        assert_eq!(app.workspace.tabs().len(), 1);
        assert_eq!(app.workspace.pane_count(), 1);
        app.persist();
    }
    assert!(state_path.exists());
    assert!(!config.exists());
    let mode = std::os::unix::fs::PermissionsExt::mode(
        &std::fs::metadata(&state_path).expect("meta").permissions(),
    );
    assert_eq!(mode & 0o777, 0o600);
    let app = CorvusApp::new(&options(config, state_path)).expect("restored app");
    assert_eq!(app.workspace.tabs().len(), 1);
    let pane = app.workspace.tabs()[0].active_pane;
    let restored_cwd = app
        .workspace
        .spec(pane)
        .and_then(|spec| spec.cwd.clone())
        .expect("cwd");
    assert_eq!(restored_cwd, canonical);
}

#[test]
fn restored_ssh_tabs_stay_pending_without_auto_connect() {
    let sandbox = Sandbox::new("restore-ssh");
    let config = sandbox.path("missing-config.toml");
    let state_path = sandbox.path("state.toml");
    let mut workspace = Workspace::new();
    workspace
        .add_tab(PaneSpec::ssh(String::from("prod")), "SSH prod", None)
        .expect("tab");
    state::save(
        &state_path,
        &state::snapshot(&workspace, &SidebarModel::default()),
    )
    .expect("save state");
    let app = CorvusApp::new(&options(config, state_path)).expect("restored app");
    assert_eq!(app.workspace.tabs().len(), 1);
    let pane = app.workspace.tabs()[0].active_pane;
    let runtime = app.runtimes.get(&pane).expect("runtime");
    assert_eq!(runtime.status, PaneStatus::Pending);
    assert!(!runtime.is_live());
}
