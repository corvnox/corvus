// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::model::pane::PaneSpec;
use support::{paint_at, smoke_app_at};

#[test]
fn workspace_bar_and_terminal_strip_overflow_keep_active_visible() {
    let (_sandbox, mut app) = smoke_app_at("overflow-bars", 900, 620);
    for index in 0..12 {
        let name = format!("Long Workspace Name {index}");
        if app.workspace.add_space(&name, None).is_some() {
            let spec = PaneSpec::local(std::env::temp_dir().into());
            app.workspace
                .add_tab(spec, &format!("Terminal {index}"), None);
        }
    }
    let active = app.workspace.active_space.expect("active");
    paint_at(&mut app, 900, 620);
    assert!(app.hit.workspace_scroll_max > 0);
    assert!(app.hit.workspaces.iter().any(|hit| hit.workspace == active));
    app.pointer = (450.0, 18.0);
    app.on_wheel(-2);
    assert!(app.scroll.workspace > 0);
    paint_at(&mut app, 900, 620);
    assert!(app.hit.workspaces.len() >= 2);

    let spec = PaneSpec::local(std::env::temp_dir().into());
    for index in 0..10 {
        app.workspace
            .add_tab(spec.clone(), &format!("Terminal {index}"), None);
    }
    let active_tab = app.workspace.active_tab_id().expect("active tab");
    paint_at(&mut app, 900, 620);
    assert!(app.hit.tab_scroll_max > 0);
    assert!(app.hit.tabs.iter().any(|hit| hit.tab == active_tab));
    app.pointer = (500.0, 50.0);
    app.on_wheel(-2);
    assert!(app.scroll.tab > 0);
    paint_at(&mut app, 900, 620);
    assert!(app.hit.tabs.len() >= 2);
}
