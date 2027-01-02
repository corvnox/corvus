// SPDX-License-Identifier: GPL-3.0-or-later

//! Main key event routing: modals, palette, search, shortcuts and PTY.

use crate::app::state::CorvusApp;
use winit::event::ElementState;
use winit::keyboard::{Key, ModifiersState, NamedKey, PhysicalKey};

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
    if super::key_escape::cancel_chrome_drag(app, logical) {
        return;
    }
    if app.modal.is_some() {
        super::modal::key(app, logical, text, mods, escape);
        return;
    }
    if app.settings_key(logical, text, mods, escape) {
        return;
    }
    if app.palette.is_some() {
        super::palette::key(app, logical, text, escape);
        return;
    }
    if app.context.is_some() && super::context::key(app, logical, escape) {
        return;
    }
    if app.files_key(logical, text, mods, escape) {
        return;
    }
    if app.welcome_key(logical, escape) {
        return;
    }
    if app.layouts_key(logical, text, escape) {
        return;
    }
    if app.detached_key(logical, escape) {
        return;
    }
    if app.search_focused {
        super::search::key(app, logical, text, escape);
        return;
    }
    if app.inline_rename.is_some() && super::inline::key(app, logical, text, escape) {
        return;
    }
    if app.sidebar.keyboard_focused && super::sidebar::key(app, logical, mods, escape) {
        return;
    }
    if app.copy_mode_key(logical) {
        return;
    }
    if app.search_key(logical, text, mods, escape) {
        return;
    }
    if let Some(action) = shortcut_action(app, logical, mods) {
        app.run_command(action);
        return;
    }
    let local = mods.is_empty() || (!mods.control_key() && !mods.alt_key() && !mods.super_key());
    if local && super::local::key(app, logical) {
        return;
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
            if runtime.scroll_offset > 0 {
                runtime.scroll_offset = 0;
                runtime.surface_dirty = true;
            }
            let _ = runtime.send_key(&event);
            app.dirty = true;
        }
    }
}
