// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::CorvusApp;
use support::paint_hit;
use winit::event::ElementState;
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};

fn key(app: &mut CorvusApp, logical: Key, code: KeyCode, mods: ModifiersState) {
    app.on_key(
        PhysicalKey::Code(code),
        &logical,
        None,
        ElementState::Pressed,
        mods,
        false,
    );
}

#[test]
fn overlays_are_keyboard_operable() {
    let (_sandbox, mut app) = support::smoke_app_painted("keyboard-overlays");
    app.chrome_drag = None;
    app.open_palette();
    app.sync_motion();
    paint_hit(&mut app);
    key(
        &mut app,
        Key::Named(NamedKey::ArrowDown),
        KeyCode::ArrowDown,
        ModifiersState::empty(),
    );
    key(
        &mut app,
        Key::Named(NamedKey::Escape),
        KeyCode::Escape,
        ModifiersState::empty(),
    );
    assert!(app.palette.is_none());
    app.sync_motion();
    app.open_theme_modal();
    app.sync_motion();
    paint_hit(&mut app);
    let mods = ModifiersState::empty();
    key(&mut app, Key::Named(NamedKey::Tab), KeyCode::Tab, mods);
    key(&mut app, Key::Named(NamedKey::Tab), KeyCode::Tab, mods);
    let model = app.build_chrome_model(1280, 800);
    assert!(matches!(
        model.modal,
        Some(corvus::ui::model::ModalView::Theme(_))
    ));
    key(
        &mut app,
        Key::Named(NamedKey::Escape),
        KeyCode::Escape,
        mods,
    );
    assert!(app.modal.is_none());
}
