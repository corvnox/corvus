// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use std::thread;
use std::time::Duration;

use corvnox_session::daemon::{Daemon, DaemonConfig};
use corvnox_session::ipc::auth::TokenStore;
use corvnox_session::ipc::payload::NewSpec;
use corvnox_session::ipc::{Capability, IpcClient};
use corvnox_session::persist::SessionPaths;
use support::Sandbox;

#[test]
fn session_daemon_roundtrip_with_real_pty() {
    let sandbox = Sandbox::new("daemon");
    let paths = SessionPaths::with_root(sandbox.root());
    let config = DaemonConfig::new(paths.clone()).with_poll_interval(Duration::from_millis(5));
    let handle = Daemon::spawn(config).expect("daemon");
    let tokens = TokenStore::load(&paths.auth_file()).expect("tokens");
    let token = tokens
        .token_for(Capability::OwnPane)
        .expect("own-pane token");
    let mut client =
        IpcClient::connect(&paths.socket_file(), token, Capability::OwnPane).expect("connect");
    assert_eq!(client.granted_capability(), Capability::OwnPane);
    let spec = NewSpec {
        cols: 80,
        rows: 24,
        program: String::from("/bin/sh"),
        args: vec![String::from("-c"), String::from("printf DAEMON_PTY_OK")],
    };
    let pane = client.new_pane(&spec).expect("new pane");
    let panes = client.list().expect("list");
    assert!(panes.iter().any(|info| info.id == pane));
    let mut output = Vec::new();
    let mut offset = 0u64;
    for _ in 0..300 {
        let chunk = client.attach(pane, offset, 8192, false).expect("attach");
        if !chunk.bytes.is_empty() {
            output.extend_from_slice(&chunk.bytes);
            offset = chunk.next;
        }
        if output.windows(14).any(|window| window == b"DAEMON_PTY_OK") {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    let text = String::from_utf8_lossy(&output);
    assert!(text.contains("DAEMON_PTY_OK"), "output: {text}");
    client.resize(pane, 40, 10).expect("resize");
    client.close(pane).expect("close");
    handle.shutdown().expect("shutdown");
}
