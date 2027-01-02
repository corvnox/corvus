// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::platform::SystemAppearance;
use corvus::theme::{ThemeMode, ThemePreset};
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
fn hot_appearance_change_and_manual_override_win() {
    let (_sandbox, mut app) = smoke_app_at("theme-auto", 1280, 800);
    app.config.theme.mode = Some(ThemeMode::Auto);
    app.config.theme.light_preset = ThemePreset::Paper;
    app.config.theme.dark_preset = ThemePreset::Berlin;
    app.apply_theme();
    app.set_system_appearance(SystemAppearance::Light);
    assert_eq!(app.theme.preset_label(), "paper");
    app.set_system_appearance(SystemAppearance::Dark);
    assert_eq!(app.theme.preset_label(), "berlin");
    app.set_system_appearance(SystemAppearance::Unknown);
    assert_eq!(app.theme.preset_label(), "berlin");
    app.config.theme.accent = Some(String::from("#123456"));
    app.apply_theme();
    assert_eq!(app.theme.accent, corvnox_types::Rgb8::new(0x12, 0x34, 0x56));
    app.set_system_appearance(SystemAppearance::Light);
    assert_eq!(app.theme.accent, corvnox_types::Rgb8::new(0x12, 0x34, 0x56));
}

#[test]
fn theme_panel_edits_ansi_options_and_color_picker() {
    let (_sandbox, mut app) = smoke_app_at("theme-panel", 1280, 800);
    app.open_theme_modal();
    paint_hit(&mut app);
    app.modal_hit(corvus::ui::hit::ModalHit::ThemeOption(0));
    app.modal_hit(corvus::ui::hit::ModalHit::ThemeOption(0));
    app.modal_hit(corvus::ui::hit::ModalHit::ThemeOption(0));
    app.modal_hit(corvus::ui::hit::ModalHit::ThemeOption(3));
    app.modal_hit(corvus::ui::hit::ModalHit::ThemeOption(4));
    app.modal_hit(corvus::ui::hit::ModalHit::ThemeAnsi(2));
    for _ in 0..6 {
        key(
            &mut app,
            Key::Named(NamedKey::Backspace),
            KeyCode::Backspace,
        );
    }
    for ch in "00ff00".chars() {
        key(
            &mut app,
            Key::Character(ch.to_string().into()),
            KeyCode::KeyA,
        );
    }
    app.modal_hit(corvus::ui::hit::ModalHit::ThemeToken(18));
    app.modal_hit(corvus::ui::hit::ModalHit::ThemeColorPick(3));
    let model = app.build_chrome_model(1280, 800);
    match model.modal {
        Some(corvus::ui::model::ModalView::Theme(view)) => {
            assert_eq!(view.ansi.len(), 16);
            assert_eq!(view.options.len(), 5);
            assert_eq!(view.contrast.len(), 3);
            assert!(view.tokens[18].0.to_ascii_lowercase().contains("accent"));
        }
        _ => panic!("theme view"),
    }
    app.modal_hit(corvus::ui::hit::ModalHit::ThemeSave);
    assert!(app.config_path.exists());
    assert_eq!(app.config.theme.mode, Some(ThemeMode::Auto));
    assert_eq!(
        app.config.theme.background_mode,
        corvus::theme::BackgroundMode::Gradient
    );
    assert!(app.config.theme.high_contrast);
    assert_eq!(
        app.config.theme.ansi.get("2").map(String::as_str),
        Some("#00ff00")
    );
    assert!(app.config.theme.accent.is_some());
}
