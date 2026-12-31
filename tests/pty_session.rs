// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use std::thread;
use std::time::Duration;

use corvus::config::CorvusConfig;
use corvus::model::PaneSpec;
use corvus::ssh::SshStore;
use corvus::terminal::{PaneRuntime, SpawnContext, TerminalMetrics, spawn_for};
use corvus::theme::ResolvedTheme;
use support::Sandbox;

fn screen_text(runtime: &PaneRuntime) -> String {
    let Some(session) = &runtime.session else {
        return String::new();
    };
    let screen = session.pane().screen();
    let size = screen.size();
    let mut text = String::new();
    for row in 0..size.rows {
        text.push_str(&screen.row_text(row));
        text.push('\n');
    }
    text
}

#[test]
fn local_pty_pumps_input_and_renders_surface() {
    let sandbox = Sandbox::new("pty");
    let store = SshStore::from_dir(sandbox.root());
    let spec = PaneSpec::local(Some(sandbox.root().to_path_buf()));
    let context = SpawnContext {
        profiles: &[],
        ssh: &store,
        colors: ResolvedTheme::berlin().terminal_colors(),
        scrollback_lines: 2_000,
    };
    let session = spawn_for(&spec, 80, 24, &context).expect("spawn shell");
    let mut runtime = PaneRuntime::live(session, 80, 24, Some(sandbox.root().to_path_buf()));
    for _ in 0..40 {
        let _ = runtime.pump();
        thread::sleep(Duration::from_millis(5));
    }
    runtime
        .send_paste("printf CORVUS_PTY_OK\n")
        .expect("send input");
    let mut seen = false;
    for _ in 0..400 {
        let _ = runtime.pump().expect("pump");
        if screen_text(&runtime).contains("CORVUS_PTY_OK") {
            seen = true;
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    assert!(seen, "screen: {}", screen_text(&runtime));
    let mut metrics = TerminalMetrics::from_config(&CorvusConfig::default(), 1.0);
    runtime
        .render(&mut metrics, ResolvedTheme::berlin().render_theme(), 0.25)
        .expect("render");
    let surface = runtime.surface.as_ref().expect("surface");
    assert!(surface.width() > 0 && surface.height() > 0);
}
