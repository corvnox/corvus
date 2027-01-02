// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use std::time::Duration;

use corvus::app::CorvusApp;
use corvus::model::pane::PaneSpec;
use corvus::model::split::Axis;
use support::smoke_app_painted;

fn exiting_spec() -> PaneSpec {
    let mut spec = PaneSpec::local(Some(std::env::temp_dir()));
    spec.program = Some(String::from("/bin/sh"));
    spec.args = vec![String::from("-c"), String::from("exit 0")];
    spec
}

fn live_spec() -> PaneSpec {
    PaneSpec::local(Some(std::env::temp_dir()))
}

fn pump_until(app: &mut CorvusApp, mut done: impl FnMut(&CorvusApp) -> bool) {
    for _ in 0..400 {
        app.pump_all();
        if done(app) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("terminal exit did not trigger auto-close");
}

#[test]
fn exited_split_pane_collapses_so_remaining_pane_takes_full_area() {
    let (_sandbox, mut app) = smoke_app_painted("exit-split");
    let (tab, live_pane) = app
        .open_spec_tab(live_spec(), "Live", None)
        .expect("live tab");
    let exiting_pane = app
        .split_active(Axis::Rows, exiting_spec())
        .expect("exiting split");
    assert_eq!(
        app.workspace.active().map(|t| t.active_pane),
        Some(exiting_pane)
    );
    let _ = app.pane_text_mut(exiting_pane);
    pump_until(&mut app, |app| {
        app.workspace
            .tab(tab)
            .is_some_and(|tab| tab.panes() == vec![live_pane])
    });
    let active = app.workspace.tab(tab).expect("tab remains");
    assert_eq!(active.active_pane, live_pane);
    assert!(!app.runtimes.contains_key(&exiting_pane));
    assert!(app.pane_text(exiting_pane).is_none());
    let regions = app.regions(1280, 800);
    let layout = app.active_split_layout(regions.panes);
    assert_eq!(layout.slots.len(), 1);
    let gap = app.island_gap_px() as i32;
    let expected = corvus::geometry::Rect::new(
        regions.panes.x + gap,
        regions.panes.y + gap,
        regions.panes.width.saturating_sub((gap * 2) as u32),
        regions.panes.height.saturating_sub((gap * 2) as u32),
    );
    assert_eq!(layout.slots[0].rect, expected);
    assert!(layout.dividers.is_empty());
}

#[test]
fn exited_last_pane_closes_tab_and_leaves_no_layout_or_notice() {
    let (_sandbox, mut app) = smoke_app_painted("exit-last");
    let workspace = app.workspace.add_space("Exit workspace", None).expect("ws");
    let (tab, pane) = app
        .open_spec_tab(exiting_spec(), "Only", None)
        .expect("exiting tab");
    let closed_before = app.closed_items.len();
    app.notice = None;
    pump_until(&mut app, |app| {
        app.workspace.tab(tab).is_none() && !app.runtimes.contains_key(&pane)
    });
    assert!(app.notice.is_none());
    assert_eq!(app.closed_items.len(), closed_before);
    assert!(app.pane_text(pane).is_none());
    assert!(app.workspace.space(workspace).is_some());
    assert!(
        app.workspace
            .space(workspace)
            .is_some_and(|s| s.tabs.is_empty())
    );
    assert!(app.workspace.active().is_none());
    let regions = app.regions(1280, 800);
    assert!(app.active_split_layout(regions.panes).slots.is_empty());
}
