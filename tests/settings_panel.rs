// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::SettingsTab;
use support::{paint_hit, smoke_app_at};
use winit::event::ElementState;
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};

fn key(app: &mut corvus::app::CorvusApp, logical: Key, code: KeyCode) {
    app.on_key(
        PhysicalKey::Code(code),
        &logical,
        None,
        ElementState::Pressed,
        ModifiersState::empty(),
        false,
    );
}

#[test]
fn settings_adjust_live_preview_revert_reset_and_save() {
    let (sandbox, mut app) = smoke_app_at("settings-general", 1280, 800);
    app.open_settings();
    assert_eq!(
        app.settings.as_ref().map(|s| s.tab),
        Some(SettingsTab::General)
    );
    paint_hit(&mut app);
    assert!(app.hit.settings_panel.is_some());
    assert!(!app.hit.settings_rows.is_empty());

    app.settings_push_filter("Font size");
    app.settings_move(-10);
    let before = app.config.font.size;
    app.settings_adjust_selected(1);
    assert!(app.config.font.size > before);
    assert!(
        app.settings
            .as_ref()
            .is_some_and(|s| s.working.font.size > before)
    );

    for _ in 0.."Font size".len() {
        app.settings_backspace_filter();
    }
    app.settings_push_filter("Language");
    let language = app.language;
    app.settings_adjust_selected(1);
    assert_ne!(app.language, language);
    app.settings_revert();
    assert_eq!(app.language, language);
    assert_eq!(app.config.font.size, before);

    for _ in 0.."Language".len() {
        app.settings_backspace_filter();
    }
    app.settings_push_filter("Font size");
    app.settings_adjust_selected(1);
    let adjusted = app.config.font.size;
    app.settings_save();
    assert!(app.notice.is_some());
    let saved = corvus::config::load(&app.config_path).expect("load saved");
    assert_eq!(saved.font.size, adjusted);

    app.settings_reset();
    assert_eq!(
        app.config.font.size,
        corvus::config::CorvusConfig::default().font.size
    );

    app.settings_adjust_selected(1);
    let unsaved = app.config.font.size;
    assert_ne!(unsaved, corvus::config::CorvusConfig::default().font.size);
    key(&mut app, Key::Named(NamedKey::Escape), KeyCode::Escape);
    assert!(app.settings.is_none());
    assert_eq!(app.config.font.size, adjusted);

    let _ = sandbox;
}
