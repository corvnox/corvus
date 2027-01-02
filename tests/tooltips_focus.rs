// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use std::time::{Duration, Instant};

use corvus::app::FocusArea;
use corvus::i18n::{Language, keys, text};
use corvus::model::sidebar::SidebarItem;
use corvus::ui::model::ChromeButton;
use support::{paint_hit, smoke_app_at};

#[test]
fn tooltip_appears_after_delay_and_respects_reduced_motion() {
    let (_sandbox, mut app) = smoke_app_at("tooltip", 1280, 800);
    app.hover.button = Some(ChromeButton::NewWorkspace);
    app.anim.hover_started = Instant::now();
    let fresh = app.build_chrome_model(1280, 800);
    assert!(fresh.tooltip.is_none());

    app.anim.hover_started = Instant::now() - Duration::from_secs(1);
    let model = app.build_chrome_model(1280, 800);
    let tooltip = model.tooltip.as_ref().expect("tooltip");
    assert_eq!(
        tooltip.text,
        text(Language::En, keys::chrome::BAR_NEW_WORKSPACE)
    );
    paint_hit(&mut app);
    assert!(app.hit.tooltip.is_some());

    app.config.motion.reduced = true;
    app.config.motion.respect_reduced_motion = true;
    let reduced = app.build_chrome_model(1280, 800);
    assert!(reduced.tooltip.is_none());
    app.config.motion.reduced = false;
}

#[test]
fn tooltips_for_workspaces_tabs_and_sidebar_show_sanitized_labels() {
    let (_sandbox, mut app) = smoke_app_at("tooltip-labels", 1280, 800);
    let workspace = app.workspace.spaces[1].id;
    app.hover.workspace = Some(workspace);
    app.anim.hover_started = Instant::now() - Duration::from_secs(1);
    let title = app.workspace.space(workspace).expect("space").title.clone();
    let model = app.build_chrome_model(1280, 800);
    assert_eq!(model.tooltip.expect("tooltip").text, title);

    app.hover.workspace = None;
    app.hover_sidebar = Some(SidebarItem::Workspace(workspace));
    let model = app.build_chrome_model(1280, 800);
    assert_eq!(model.tooltip.expect("tooltip").text, title);

    let tab = app.workspace.tabs()[0].id;
    app.hover_sidebar = None;
    app.hover.tab = Some(tab);
    let model = app.build_chrome_model(1280, 800);
    assert!(!model.tooltip.expect("tooltip").text.is_empty());
}

#[test]
fn focus_rings_cover_bars_sidebar_and_overlays() {
    let (_sandbox, mut app) = smoke_app_at("focus-rings", 1280, 800);
    app.focus_area = FocusArea::Tabs;
    paint_hit(&mut app);
    let tabs_ring = app.hit.focus_ring.expect("tabs ring");
    let regions = app.regions(1280, 800);
    assert_eq!(tabs_ring.width, regions.terminal_tabs.width - 2);

    app.focus_area = FocusArea::Workspaces;
    paint_hit(&mut app);
    let ws_ring = app.hit.focus_ring.expect("workspaces ring");
    assert_eq!(ws_ring.width, regions.tab_bar.width - 2);

    app.sidebar.keyboard_focused = true;
    paint_hit(&mut app);
    let model = app.build_chrome_model(1280, 800);
    assert_eq!(model.focus_area, FocusArea::Sidebar);
    assert!(app.hit.focus_ring.is_some());

    app.sidebar.keyboard_focused = false;
    app.smoke = false;
    app.open_quick_open();
    paint_hit(&mut app);
    let model = app.build_chrome_model(1280, 800);
    assert_eq!(model.focus_area, FocusArea::Overlay);
}

#[test]
fn palette_rows_track_pointer_hover() {
    let (_sandbox, mut app) = smoke_app_at("palette-hover", 1280, 800);
    app.chrome_drag = None;
    app.open_palette();
    paint_hit(&mut app);
    assert!(app.hit.palette_rows.len() > 1);
    let rect = app.hit.palette_rows[1];
    let x = rect.x as f64 + rect.width as f64 / 2.0;
    let y = rect.y as f64 + rect.height as f64 / 2.0;
    app.on_mouse_move(x, y);
    assert_eq!(app.palette.as_ref().map(|state| state.selected), Some(1));
}
