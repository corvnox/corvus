// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::{A11yBridge, FocusArea, SystemA11yBridge};
use corvus::model::palette::CommandAction;
use corvus::platform::{HostKind, SystemAppearance, for_host, host};
use corvus::ui::a11y::A11yTree;
use support::{paint_hit, smoke_app_at};

#[test]
fn dpi_matrix_scales_chrome_hits_and_paints() {
    let (_sandbox, mut app) = smoke_app_at("dpi-parity", 1280, 800);
    for scale in [1.0_f64, 1.25, 1.5, 2.0] {
        app.set_scale(scale);
        app.sidebar.visible = true;
        paint_hit(&mut app);
        let regions = app.regions(1280, 800);
        assert!(regions.panes.width > 0 && regions.panes.height > 0);
        let new_tab = app.hit.new_tab.expect("new tab hit");
        let expected = (24.0 * scale) as u32;
        assert!(
            new_tab.width + 1 >= expected,
            "scale {scale}: width {} expected >= {expected}",
            new_tab.width
        );
        assert!(app.hit.workspaces.iter().all(|hit| hit.rect.width >= 24));
        assert!(!app.hit.tabs.is_empty());
        assert!(!app.hit.panes.is_empty());
        let model = app.build_chrome_model(1280, 800);
        assert!(!model.workspaces.items.is_empty());
    }
}

#[test]
fn fullscreen_and_zen_toggle_keep_panes_and_restore_chrome() {
    let (_sandbox, mut app) = smoke_app_at("zen-fullscreen", 1280, 800);
    app.chrome_drag = None;
    app.run_command(CommandAction::ToggleFullscreen);
    assert!(app.fullscreen);
    app.run_command(CommandAction::ToggleFullscreen);
    assert!(!app.fullscreen);

    let zones = app.workspace.tabs().len();
    app.run_command(CommandAction::ToggleZen);
    assert!(app.zen);
    let regions = app.regions(1280, 800);
    assert_eq!(regions.tab_bar.height, 0);
    assert_eq!(regions.sidebar.width, 0);
    assert_eq!(regions.status.height, 0);
    assert_eq!(regions.panes, corvus::geometry::Rect::new(0, 0, 1280, 800));
    paint_hit(&mut app);
    assert!(app.hit.workspaces.is_empty());
    assert!(app.hit.tabs.is_empty());
    assert!(!app.hit.panes.is_empty());
    assert_eq!(app.workspace.tabs().len(), zones);

    app.focus_area = FocusArea::Pane;
    app.run_command(CommandAction::ToggleZen);
    assert!(!app.zen);
    paint_hit(&mut app);
    assert!(!app.hit.workspaces.is_empty());
    assert!(!app.hit.tabs.is_empty());
}

#[test]
fn high_contrast_a11y_bridge_and_platform_matrix_fallbacks() {
    let (_sandbox, mut app) = smoke_app_at("platform-parity", 1280, 800);
    app.set_system_high_contrast(true);
    assert!(app.theme.high_contrast);
    app.set_system_high_contrast(false);
    assert!(!app.theme.high_contrast);

    let mut bridge = A11yBridge::default();
    let published = app.publish_accessibility(&mut bridge).expect("publish");
    assert!(published > 0);
    assert_eq!(bridge.last_nodes, published);
    assert!(!bridge.backend().is_empty());
    assert_eq!(bridge.published, 1);
    let empty = A11yTree::default();
    assert!(bridge.publish(&empty).is_err());

    for kind in [HostKind::Linux, HostKind::Windows, HostKind::Macos] {
        let caps = for_host(kind);
        assert!(!caps.ui_font.is_empty() && !caps.mono_font.is_empty());
    }
    assert_eq!(
        host().primary_label(),
        match host() {
            HostKind::Macos => "Cmd",
            _ => "Ctrl",
        }
    );
    assert_eq!(
        SystemAppearance::parse("LIGHT"),
        Some(SystemAppearance::Light)
    );
    assert_eq!(SystemAppearance::Unknown.as_str(), "unknown");
}
