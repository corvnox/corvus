// SPDX-License-Identifier: GPL-3.0-or-later

//! Main key event routing: modals, palette, search, shortcuts and PTY.

use winit::event::ElementState;
use winit::keyboard::{Key, ModifiersState, NamedKey, PhysicalKey};

use crate::app::state::CorvusApp;

use super::shortcuts::{active_pane, pending_ssh_pane, shortcut_action};

/// Routes one key event to modal, palette, sidebar search, shortcuts or PTY.
#[allow(clippy::too_many_arguments)]
pub fn on_key(
    app: &mut CorvusApp,
    physical: PhysicalKey,
    logical: &Key,
    text: Option<&str>,
    state: ElementState,
    mods: ModifiersState,
    repeat: bool,
) {
    if state != ElementState::Pressed {
        return;
    }
    app.modifiers = mods;
    let escape = matches!(logical, Key::Named(NamedKey::Escape));
    if app.modal.is_some() {
        super::modal::key(app, logical, text, mods, escape);
        return;
    }
    if app.palette.is_some() {
        super::palette::key(app, logical, text, escape);
        return;
    }
    if escape && app.context.is_some() {
        app.context = None;
        app.dirty = true;
        return;
    }
    if app.context.is_some() {
        app.context = None;
        app.dirty = true;
    }
    if app.search_focused {
        super::search::key(app, logical, text, escape);
        return;
    }
    if mods.control_key()
        && mods.shift_key()
        && !mods.alt_key()
        && !mods.super_key()
        && matches!(logical, Key::Character(chars) if chars.chars().next().is_some_and(|c| c.eq_ignore_ascii_case(&'p')))
    {
        app.open_palette();
        return;
    }
    if let Some(action) = shortcut_action(logical, mods) {
        app.run_command(action);
        return;
    }
    if mods.is_empty() || (!mods.control_key() && !mods.alt_key() && !mods.super_key()) {
        if matches!(logical, Key::Named(NamedKey::F2)) {
            if let Some(tab) = app.workspace.active() {
                let id = tab.id;
                let title = tab.title.clone();
                app.modal = Some(crate::app::modal::rename_prompt(id, &title));
                app.dirty = true;
            }
            return;
        }
        if matches!(logical, Key::Named(NamedKey::F6)) {
            app.toggle_zoom();
            return;
        }
    }
    if matches!(logical, Key::Named(NamedKey::Enter))
        && let Some(name) = pending_ssh_pane(app)
    {
        app.request_ssh_connect(&name);
        return;
    }
    let _ = repeat;
    if let Some(event) = window::input::map_key_event(physical, logical, text, state, mods) {
        let Some(pane) = active_pane(app) else {
            return;
        };
        if let Some(runtime) = app.runtimes.get_mut(&pane) {
            let _ = runtime.send_key(&event);
            app.dirty = true;
        }
    }
}
