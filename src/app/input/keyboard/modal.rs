// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal keyboard handling.

use winit::keyboard::{Key, ModifiersState, NamedKey};

use crate::app::actions::{modal_backspace, modal_enter, modal_tab, modal_text, modal_toggle};
use crate::app::modal::ModalState;
use crate::app::state::CorvusApp;

pub(super) fn key(
    app: &mut CorvusApp,
    logical: &Key,
    text: Option<&str>,
    mods: ModifiersState,
    escape: bool,
) {
    if escape {
        match app.modal.as_mut() {
            Some(ModalState::Ssh(state)) => {
                if state.edit.is_some() {
                    state.edit = None;
                } else if state.confirm.is_some() {
                    state.confirm = None;
                } else {
                    app.modal = None;
                }
            }
            Some(_) => app.modal = None,
            None => {}
        }
        app.dirty = true;
        return;
    }
    match logical {
        Key::Named(NamedKey::Enter) => modal_enter(app),
        Key::Named(NamedKey::Tab) => {
            modal_tab(app, mods.shift_key());
            app.dirty = true;
        }
        Key::Named(NamedKey::Backspace) => {
            modal_backspace(app);
            app.dirty = true;
        }
        Key::Named(NamedKey::Space) => modal_toggle(app),
        Key::Character(chars) => modal_text(app, text.unwrap_or(chars.as_str())),
        _ => {}
    }
}
