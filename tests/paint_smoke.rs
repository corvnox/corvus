// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::smoke::verify_painted;
use corvus::app::{AppOptions, CorvusApp};
use corvus::ui::paint::{Painted, paint};
use support::Sandbox;

#[test]
fn smoke_paints_sidebar_tabs_splits_and_surfaces() {
    let sandbox = Sandbox::new("paint");
    let config = sandbox.path("missing-config.toml");
    let mut app = CorvusApp::new(&AppOptions {
        smoke: true,
        config: Some(config),
        ..AppOptions::default()
    })
    .expect("app");
    let (width, height) = (1280, 800);
    app.size = (width, height);
    let model = app.build_chrome_model(width, height);
    assert!(model.sidebar.model.visible);
    assert!(model.workspaces.items.len() >= 2);
    assert!(model.tabs.tabs.len() >= 2);
    assert!(!model.panes.layout.dividers.is_empty());
    let Painted { canvas, hit } = paint(&model, &mut app.fonts);
    assert!(
        canvas
            .rgba()
            .iter()
            .skip(3)
            .step_by(4)
            .any(|alpha| *alpha > 0)
    );
    assert!(hit.workspaces.len() >= 2);
    assert!(hit.tabs.len() >= 2);
    assert!(hit.new_workspace.is_some());
    assert!(!hit.sidebar_items.is_empty());
    assert!(!hit.dividers.is_empty());
    app.hit = hit;
    app.chrome_canvas = Some(canvas);
    app.sync_and_render_panes(width, height)
        .expect("render panes");
    let canvas = app.chrome_canvas.as_ref().expect("canvas");
    let report = verify_painted(&app, canvas, &app.hit).expect("painted smoke");
    assert!(report.workspaces >= 2);
    assert!(report.tabs >= 2);
    assert!(report.panes >= 2);
    assert!(report.surfaces >= 1);
    assert!(report.sidebar_pixels > 0);
    assert!(report.tab_pixels > 0);
    assert!(report.terminal_tab_pixels > 0);
    assert!(report.divider_pixels > 0);
    assert!(report.sidebar_workspaces >= 2);
    assert!(report.sidebar_terminals >= 2);
}
