// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use std::process::Command;
use std::thread;
use std::time::Duration;

use corvus::model::PaneSpec;
use corvus::ssh::SshStore;
use corvus::terminal::{SpawnContext, spawn_for};
use corvus::theme::ResolvedTheme;
use support::{Sandbox, write_executable};

#[test]
fn fake_ssh_uses_strict_argv_and_host_key_policy() {
    let sandbox = Sandbox::new("ssh");
    let profile_dir = sandbox.path("ssh");
    std::fs::create_dir_all(&profile_dir).expect("ssh dir");
    std::fs::write(
        profile_dir.join("prod.toml"),
        "host = \"example.com\"\nuser = \"alice\"\nport = 2222\n",
    )
    .expect("profile");
    let log = sandbox.path("ssh.log");
    let script = sandbox.path("ssh-fake");
    let log_display = log.display().to_string();
    write_executable(
        &script,
        &format!(
            "#!/bin/sh\n{{ for arg in \"$@\"; do printf '%s\\n' \"$arg\"; done; }} > '{log_display}'\nexit 0\n"
        ),
    );
    let status = Command::new(std::env::current_exe().expect("exe"))
        .arg("--exact")
        .arg("fake_ssh_child")
        .arg("--nocapture")
        .env("CORVUS_SSH_CHILD", "1")
        .env("CORVNOX_SSH_BIN", &script)
        .env("CORVNOX_SSH_CONFIG", &profile_dir)
        .env("CORVUS_FAKE_LOG", &log)
        .status()
        .expect("run child");
    assert!(status.success());
    let contents = std::fs::read_to_string(&log).expect("ssh log");
    let lines: Vec<&str> = contents.lines().collect();
    assert!(lines.contains(&"StrictHostKeyChecking=yes"));
    assert!(lines.contains(&"ForwardAgent=no"));
    assert!(lines.contains(&"--"));
    assert!(lines.contains(&"example.com"));
    assert!(lines.contains(&"alice"));
    assert!(lines.contains(&"2222"));
    assert!(!contents.to_lowercase().contains("password"));
}

#[test]
fn fake_ssh_child() {
    if std::env::var_os("CORVUS_SSH_CHILD").is_none() {
        return;
    }
    let store = SshStore::from_env().expect("store");
    let spec = PaneSpec::ssh(String::from("prod"));
    let context = SpawnContext {
        profiles: &[],
        ssh: &store,
        colors: ResolvedTheme::berlin().terminal_colors(),
        scrollback_lines: 1_000,
    };
    let mut session = spawn_for(&spec, 80, 24, &context).expect("spawn ssh");
    for _ in 0..200 {
        let _ = session.pump();
        if session.pane().exit_info().is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    let log = std::env::var("CORVUS_FAKE_LOG").expect("log path");
    assert!(std::path::Path::new(&log).exists(), "fake ssh never ran");
}
