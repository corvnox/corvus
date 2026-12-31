// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar workspace-tree keyboard navigation dispatch.

mod actions;
mod nav;

use winit::keyboard::{Key, ModifiersState, NamedKey};

use crate::app::state::CorvusApp;

pub(super) fn key(app: &mut CorvusApp, logical: &Key, mods: ModifiersState, escape: bool) -> bool {
    if escape {
        app.sidebar.keyboard_focused = false;
        app.dirty = true;
        return true;
    }
    if mods.alt_key() || mods.super_key() {
        return false;
    }
    let ctrl = mods.control_key();
    if ctrl
        && !mods.shift_key()
        && matches!(logical, Key::Character(ch) if ch.eq_ignore_ascii_case("w"))
    {
        actions::close_focused(app);
        return true;
    }
    if ctrl {
        return false;
    }
    match logical {
        Key::Named(NamedKey::ArrowDown) => nav::move_focus(app, 1),
        Key::Named(NamedKey::ArrowUp) => nav::move_focus(app, -1),
        Key::Named(NamedKey::Home) => nav::focus_edge(app, false),
        Key::Named(NamedKey::End) => nav::focus_edge(app, true),
        Key::Named(NamedKey::ArrowRight) => nav::expand_or_child(app),
        Key::Named(NamedKey::ArrowLeft) => nav::collapse_or_parent(app),
        Key::Named(NamedKey::Enter) => actions::activate_focused(app),
        Key::Named(NamedKey::F2) => actions::rename_focused(app),
        Key::Named(NamedKey::Delete) => actions::close_focused(app),
        _ => return false,
    }
    true
}
