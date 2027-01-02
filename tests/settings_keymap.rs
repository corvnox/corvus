// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::SettingsTab;
use support::smoke_app_at;
use winit::event::ElementState;
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};

fn key(app: &mut corvus::app::CorvusApp, logical: Key, code: KeyCode, mods: ModifiersState) {
    app.on_key(
        PhysicalKey::Code(code),
        &logical,
        None,
        ElementState::Pressed,
        mods,
        false,
    );
}

fn open_keys(app: &mut corvus::app::CorvusApp, filter: &str) {
    app.open_keymap();
    app.settings_push_filter(filter);
    paint_hit_safe(app);
}

fn paint_hit_safe(app: &mut corvus::app::CorvusApp) {
    let model = app.build_chrome_model(1280, 800);
    let painted = corvus::ui::paint::paint(&model, &mut app.fonts);
    app.hit = painted.hit;
    app.chrome_canvas = Some(painted.canvas);
}

#[test]
fn keymap_capture_validates_conflicts_and_resets_actions() {
    let (_sandbox, mut app) = smoke_app_at("settings-keymap", 1280, 800);
    open_keys(&mut app, "New Terminal");
    assert_eq!(
        app.settings.as_ref().map(|s| s.tab),
        Some(SettingsTab::Keys)
    );
    app.settings_activate_selected();
    assert!(app.settings.as_ref().is_some_and(|s| s.capture.is_some()));

    let mods = ModifiersState::CONTROL | ModifiersState::ALT;
    key(&mut app, Key::Character("k".into()), KeyCode::KeyK, mods);
    assert_eq!(app.config.shortcuts.new_tab, "Ctrl+Alt+K");
    assert_eq!(app.settings.as_ref().and_then(|s| s.capture), None);

    open_keys(&mut app, "New Terminal");
    app.settings_activate_selected();
    let conflict = ModifiersState::CONTROL | ModifiersState::SHIFT;
    key(
        &mut app,
        Key::Character("n".into()),
        KeyCode::KeyN,
        conflict,
    );
    assert_eq!(app.config.shortcuts.new_tab, "Ctrl+Alt+K");
    assert!(
        app.settings
            .as_ref()
            .and_then(|s| s.error.as_ref())
            .is_some()
    );

    app.settings_activate_selected();
    let escape = NamedKey::Escape;
    key(
        &mut app,
        Key::Named(escape),
        KeyCode::Escape,
        ModifiersState::empty(),
    );
    assert!(app.settings.is_some());
    assert_eq!(app.settings.as_ref().and_then(|s| s.capture), None);

    app.settings_activate_selected();
    key(
        &mut app,
        Key::Named(NamedKey::Backspace),
        KeyCode::Backspace,
        ModifiersState::empty(),
    );
    assert_eq!(app.config.shortcuts.new_tab, "");
    key(
        &mut app,
        Key::Named(NamedKey::Delete),
        KeyCode::Delete,
        ModifiersState::empty(),
    );
    assert_eq!(app.config.shortcuts.new_tab, "Ctrl+Shift+T");
}
