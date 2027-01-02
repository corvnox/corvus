// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::{PaletteState, SettingsTab};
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
fn settings_keyboard_only_filter_tabs_and_theme_access() {
    let (_sandbox, mut app) = smoke_app_at("settings-keys", 1280, 800);
    app.palette = Some(PaletteState::new());
    app.settings = None;
    app.open_keymap();
    paint_hit(&mut app);
    assert!(app.hit.settings_rows.len() > 1);
    key(&mut app, Key::Named(NamedKey::Tab), KeyCode::Tab);
    assert_eq!(
        app.settings.as_ref().map(|s| s.tab),
        Some(SettingsTab::General)
    );
    key(&mut app, Key::Character("/".into()), KeyCode::Slash);
    assert!(app.settings.as_ref().is_some_and(|s| s.search_focused));
    key(&mut app, Key::Named(NamedKey::Space), KeyCode::Space);
    key(&mut app, Key::Named(NamedKey::Escape), KeyCode::Escape);
    assert!(app.settings.is_some());
    assert!(!app.settings.as_ref().expect("state").search_focused);

    app.settings_push_filter("Open theme panel");
    app.settings_adjust_selected(0);
    app.settings_activate_selected();
    assert!(app.settings.is_none());
    assert!(app.modal.is_some());
}
