// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::CorvusApp;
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
fn sidebar_tree_is_keyboard_operable() {
    let (_sandbox, mut app) = support::smoke_app_painted("keyboard-flow");
    app.chrome_drag = None;
    app.sidebar.keyboard_focused = true;
    key(
        &mut app,
        Key::Named(NamedKey::ArrowDown),
        KeyCode::ArrowDown,
        ModifiersState::empty(),
    );
    assert!(app.sidebar.focus.is_some());
    let first = app.workspace.spaces[0].id;
    app.sidebar
        .focus_item(Some(corvus::model::sidebar::SidebarItem::Workspace(first)));
    key(
        &mut app,
        Key::Named(NamedKey::ArrowLeft),
        KeyCode::ArrowLeft,
        ModifiersState::empty(),
    );
    assert!(app.sidebar.collapsed_workspaces.contains(&first));
    key(
        &mut app,
        Key::Named(NamedKey::ArrowRight),
        KeyCode::ArrowRight,
        ModifiersState::empty(),
    );
    assert!(!app.sidebar.collapsed_workspaces.contains(&first));
    key(
        &mut app,
        Key::Named(NamedKey::F2),
        KeyCode::F2,
        ModifiersState::empty(),
    );
    assert!(app.inline_rename.is_some());
    key(
        &mut app,
        Key::Named(NamedKey::Escape),
        KeyCode::Escape,
        ModifiersState::empty(),
    );
    assert!(app.inline_rename.is_none());
    key(
        &mut app,
        Key::Named(NamedKey::Delete),
        KeyCode::Delete,
        ModifiersState::empty(),
    );
    assert!(app.modal.is_some());
    key(
        &mut app,
        Key::Named(NamedKey::Escape),
        KeyCode::Escape,
        ModifiersState::empty(),
    );
    assert!(app.modal.is_none());
}
