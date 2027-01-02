// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use std::thread;
use std::time::Duration;

use corvus::config::CorvusConfig;
use corvus::model::PaneSpec;
use corvus::ssh::SshStore;
use corvus::terminal::{PaneRuntime, SpawnContext, TerminalMetrics, spawn_for};
use corvus::theme::ResolvedTheme;
use support::{Sandbox, paint_hit, smoke_app_at};

#[test]
fn pane_runtime_wheel_scrolls_up_and_back_to_bottom() {
    let sandbox = Sandbox::new("scroll-runtime");
    let store = SshStore::from_dir(sandbox.root());
    let spec = PaneSpec::local(Some(sandbox.root().to_path_buf()));
    let context = SpawnContext {
        profiles: &[],
        ssh: &store,
        colors: ResolvedTheme::berlin().terminal_colors(),
        scrollback_lines: 2_000,
    };
    let session = spawn_for(&spec, 80, 8, &context).expect("spawn");
    let mut runtime = PaneRuntime::live(session, 80, 8, Some(sandbox.root().to_path_buf()));
    for _ in 0..50 {
        let _ = runtime.pump();
        thread::sleep(Duration::from_millis(5));
    }
    let _ = runtime.send_paste("seq 1 80\n");
    for _ in 0..800 {
        let _ = runtime.pump();
        if runtime
            .scrollback_metrics()
            .is_some_and(|(limit, _)| limit > 20)
        {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    let (limit, _) = runtime.scrollback_metrics().expect("screen");
    assert!(limit > 10, "scrollback={limit}");
    assert_eq!(runtime.scroll_offset, 0);
    runtime.scroll_lines(3);
    assert_eq!(runtime.scroll_offset, 3);
    assert!(runtime.surface_dirty);
    let mut metrics = TerminalMetrics::from_config(&CorvusConfig::default(), 1.0);
    runtime
        .render(&mut metrics, ResolvedTheme::berlin().render_theme(), 0.0)
        .expect("render");
    assert!(!runtime.surface_dirty);
    runtime.scroll_lines(-2);
    assert_eq!(runtime.scroll_offset, 1);
    runtime.scroll_lines(-50);
    assert_eq!(runtime.scroll_offset, 0);
}

#[test]
fn app_wheel_over_pane_scrolls_active_runtime() {
    let (_sandbox, mut app) = smoke_app_at("scroll-app", 1280, 800);
    app.chrome_drag = None;
    let pane = app.workspace.active().expect("tab").active_pane;
    let runtime = app.runtimes.get_mut(&pane).expect("runtime");
    let _ = runtime.send_paste("seq 1 120\n");
    for _ in 0..400 {
        app.pump_all();
        if app
            .runtimes
            .get(&pane)
            .and_then(|rt| rt.scrollback_metrics())
            .is_some_and(|(limit, _)| limit > 15)
        {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    paint_hit(&mut app);
    let rect = app
        .hit
        .panes
        .iter()
        .find(|(_, id)| *id == pane)
        .expect("pane hit")
        .0;
    app.pointer = (
        rect.x as f64 + rect.width as f64 / 2.0,
        rect.y as f64 + rect.height as f64 / 2.0,
    );
    app.on_wheel(2);
    let offset = app.runtimes.get(&pane).expect("rt").scroll_offset;
    assert!(
        offset >= 1,
        "wheel up should scroll history, offset={offset}"
    );
    app.on_wheel(-50);
    assert_eq!(app.runtimes.get(&pane).expect("rt").scroll_offset, 0);
}
