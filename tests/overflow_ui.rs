// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::config::Density;
use corvus::model::pane::PaneSpec;
use support::{paint_at, smoke_app_at};

#[test]
fn sidebar_scrolls_with_wheel_density_and_scrollbar() {
    let (_sandbox, mut app) = smoke_app_at("overflow-sidebar", 1000, 420);
    let spec = PaneSpec::local(std::env::temp_dir().into());
    for index in 0..8 {
        let _ = app
            .workspace
            .add_tab(spec.clone(), &format!("Tab {index}"), None);
    }
    paint_at(&mut app, 1000, 420);
    assert!(app.hit.sidebar_scroll_max > 0);
    assert!(!app.hit.sidebar_items.is_empty());
    app.pointer = (40.0, 220.0);
    app.on_wheel(-3);
    assert!(app.sidebar.scroll > 0);
    paint_at(&mut app, 1000, 420);
    assert!(!app.hit.sidebar_items.is_empty());
    let comfortable: Vec<u32> = app
        .hit
        .sidebar_items
        .iter()
        .map(|(r, _)| r.height)
        .collect();
    app.sidebar.scroll = 0;
    app.config.ui.density = Density::Compact;
    paint_at(&mut app, 1000, 420);
    let compact: Vec<u32> = app
        .hit
        .sidebar_items
        .iter()
        .map(|(r, _)| r.height)
        .collect();
    assert!(compact.iter().min() < comfortable.iter().min());
}

#[test]
fn chevron_motion_respects_reduced_motion_phase() {
    let (_sandbox, mut app) = smoke_app_at("overflow-motion", 1280, 800);
    let first = app.workspace.spaces[0].id;
    app.begin_chevron_motion(first, true, false);
    app.config.motion.reduced = true;
    app.config.motion.respect_reduced_motion = true;
    let model = app.build_chrome_model(1280, 800);
    let row = model
        .sidebar
        .rows
        .iter()
        .find_map(|row| match &row.kind {
            corvus::ui::model::SidebarRowKind::Workspace(data) if data.workspace == first => {
                Some(data)
            }
            _ => None,
        })
        .expect("workspace row");
    assert_eq!(row.chevron_phase, 1.0);
    assert_eq!(model.motion.overlay, 1.0);
}
