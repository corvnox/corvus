// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::SettingsTab;
use support::smoke_app_at;
use winit::event::ElementState;
use winit::keyboard::{Key, KeyCode, ModifiersState, PhysicalKey};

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
    let model = app.build_chrome_model(1280, 800);
    let painted = corvus::ui::paint::paint(&model, &mut app.fonts);
    app.hit = painted.hit;
    app.chrome_canvas = Some(painted.canvas);
    assert_eq!(
        app.settings.as_ref().map(|s| s.tab),
        Some(SettingsTab::Keys)
    );
}

#[test]
fn keymap_save_revert_and_config_file_roundtrip() {
    let (sandbox, mut app) = smoke_app_at("settings-keymap-save", 1280, 800);
    let path = sandbox.path("config.toml");
    app.config_path = path.clone();
    open_keys(&mut app, "New Terminal");
    app.settings_activate_selected();
    let mods = ModifiersState::CONTROL | ModifiersState::ALT;
    key(&mut app, Key::Character("m".into()), KeyCode::KeyM, mods);
    let ctrl = ModifiersState::CONTROL;
    key(&mut app, Key::Character("s".into()), KeyCode::KeyS, ctrl);
    let loaded = corvus::config::load(&path).expect("load saved config");
    assert_eq!(loaded.shortcuts.new_tab, "Ctrl+Alt+M");

    open_keys(&mut app, "New Terminal");
    app.settings_activate_selected();
    key(&mut app, Key::Character("p".into()), KeyCode::KeyP, mods);
    assert_eq!(app.config.shortcuts.new_tab, "Ctrl+Alt+P");
    key(&mut app, Key::Character("z".into()), KeyCode::KeyZ, ctrl);
    assert_eq!(app.config.shortcuts.new_tab, "Ctrl+Alt+M");
    assert_eq!(
        corvus::config::load(&path).expect("load").shortcuts.new_tab,
        "Ctrl+Alt+M"
    );
}
