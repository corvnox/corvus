// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::CorvusApp;
use corvus::model::context::ContextAction;
use corvus::model::palette::CommandAction;
use support::{paint_hit, smoke_app_at};
use winit::event::ElementState;
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};

fn key(app: &mut CorvusApp, logical: Key, code: KeyCode) {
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
fn search_overlay_typing_navigation_and_escape() {
    let (_sandbox, mut app) = smoke_app_at("text-search-app", 1280, 800);
    app.chrome_drag = None;
    paint_hit(&mut app);
    let pane = app.workspace.active().expect("tab").active_pane;
    app.open_search();
    assert_eq!(app.search_pane(), Some(pane));
    key(&mut app, Key::Character("b".into()), KeyCode::KeyB);
    key(&mut app, Key::Character("e".into()), KeyCode::KeyE);
    let state = app.pane_text(pane).expect("state");
    assert_eq!(state.search.query(), "be");
    assert!(state.search_open);
    key(&mut app, Key::Named(NamedKey::Enter), KeyCode::Enter);
    key(&mut app, Key::Named(NamedKey::Escape), KeyCode::Escape);
    assert!(app.search_pane().is_none());
}

#[test]
fn selection_context_menu_enables_copy_and_copy_mode_toggles() {
    let (_sandbox, mut app) = smoke_app_at("text-app-menu", 1280, 800);
    app.chrome_drag = None;
    app.clear_text_overlays();
    paint_hit(&mut app);
    let pane = app.workspace.active().expect("tab").active_pane;
    let rect = app.cell_rect(pane, 0, 0).expect("cell");
    let x = f64::from(rect.x + 1);
    let y = f64::from(rect.y + 1);
    app.open_context_at(rect.x + 1, rect.y + 1);
    let menu = app.context.as_ref().expect("menu");
    let copy = menu
        .items
        .iter()
        .find(|item| matches!(item.action, ContextAction::CopySelection(_)))
        .expect("copy item");
    assert!(!copy.enabled);
    app.context = None;
    assert!(app.begin_selection(pane, x, y));
    app.update_selection(pane, x + 10.0, y);
    assert!(app.finish_selection());
    app.open_context_at(rect.x + 1, rect.y + 1);
    let menu = app.context.as_ref().expect("menu");
    let copy = menu
        .items
        .iter()
        .find(|item| matches!(item.action, ContextAction::CopySelection(_)))
        .expect("copy item");
    assert!(copy.enabled);
    app.context = None;
    app.run_command(CommandAction::ToggleCopyMode);
    assert_eq!(app.copy_mode_pane(), Some(pane));
    key(&mut app, Key::Character("v".into()), KeyCode::KeyV);
    key(&mut app, Key::Named(NamedKey::Escape), KeyCode::Escape);
    assert!(app.copy_mode_pane().is_none());
}
