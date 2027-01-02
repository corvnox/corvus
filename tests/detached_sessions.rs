// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use std::time::Duration;

use corvnox_session::daemon::{Daemon, DaemonConfig};
use corvnox_session::ipc::auth::TokenStore;
use corvnox_session::ipc::payload::NewSpec;
use corvnox_session::ipc::{Capability, IpcClient};
use corvnox_session::persist::SessionPaths;
use support::{Sandbox, smoke_app_at};

#[test]
fn detached_panel_lists_daemon_panes_and_reattaches_explicitly() {
    let sandbox = Sandbox::new("detached");
    let paths = SessionPaths::with_root(sandbox.root());
    let config = DaemonConfig::new(paths.clone()).with_poll_interval(Duration::from_millis(5));
    let handle = Daemon::spawn(config).expect("daemon");
    let tokens = TokenStore::load(&paths.auth_file()).expect("tokens");
    let token = tokens.token_for(Capability::OwnPane).expect("token");
    let mut client =
        IpcClient::connect(&paths.socket_file(), token, Capability::OwnPane).expect("connect");
    let spec = NewSpec {
        cols: 80,
        rows: 24,
        program: String::from("/bin/sh"),
        args: vec![String::from("-c"), String::from("sleep 2")],
    };
    let pane = client.new_pane(&spec).expect("new pane");

    let (_app_sandbox, mut app) = smoke_app_at("detached-app", 1280, 800);
    assert!(app.open_detached_root(sandbox.root()).is_ok());
    let state = app.detached.as_ref().expect("detached panel");
    assert!(state.sessions.iter().any(|info| info.id == pane));
    assert_eq!(state.selected, 0);

    let tabs_before = app.workspace.tabs().len();
    let selected = app.detached.as_ref().expect("state").selected;
    let id = app.detached.as_ref().expect("state").sessions[selected].id;
    app.detached_reattach_selected();
    assert!(app.detached.is_none());
    assert_eq!(app.workspace.tabs().len(), tabs_before + 1);
    let active = app.workspace.active().expect("tab");
    let spec = app.workspace.spec(active.active_pane).expect("spec");
    assert_eq!(spec.program.as_deref(), Some("/bin/sh"));
    assert!(spec.args.iter().any(|arg| arg == "attach"));
    assert!(spec.args.iter().any(|arg| arg == "--input"));
    assert!(spec.args.iter().any(|arg| arg == &id.to_string()));

    client.close(pane).ok();
    handle.shutdown().expect("shutdown");
}

#[test]
fn missing_daemon_degrades_with_notice_and_no_auto_reattach() {
    let sandbox = Sandbox::new("detached-missing");
    let (_s, mut app) = smoke_app_at("detached-missing-app", 1280, 800);
    let missing = sandbox.path("no-daemon-here");
    assert!(app.open_detached_root(&missing).is_err());
    assert!(app.detached.is_none());
    let tabs_before = app.workspace.tabs().len();
    app.detached_reattach_selected();
    assert_eq!(app.workspace.tabs().len(), tabs_before);
}
