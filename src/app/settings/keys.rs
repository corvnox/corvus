// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard routing for the settings panel and keymap editor.

use winit::keyboard::{Key, ModifiersState, NamedKey};

use crate::app::state::CorvusApp;

use super::model::SettingsTab;

impl CorvusApp {
    /// Routes one key to the settings overlay; consumes all keys while open.
    pub fn settings_key(
        &mut self,
        logical: &Key,
        text: Option<&str>,
        mods: ModifiersState,
        escape: bool,
    ) -> bool {
        if self.settings.is_none() {
            return false;
        }
        if self.settings_capture_input(logical, mods, escape) {
            return true;
        }
        if self.settings_edit_input(logical, text, mods, escape) {
            return true;
        }
        let Some(state) = self.settings.as_ref() else {
            return true;
        };
        let search_focused = state.search_focused;
        let tab = state.tab;
        if mods.control_key() {
            match logical {
                Key::Character(chars) if chars.eq_ignore_ascii_case("s") => self.settings_save(),
                Key::Character(chars) if chars.eq_ignore_ascii_case("z") => {
                    if mods.shift_key() {
                        self.settings_reset();
                    } else {
                        self.settings_revert();
                    }
                }
                _ => {}
            }
            return true;
        }
        if escape {
            if search_focused {
                self.settings_toggle_search();
            } else {
                self.settings_close();
            }
            return true;
        }
        if search_focused {
            match logical {
                Key::Named(NamedKey::Enter) => self.settings_toggle_search(),
                Key::Named(NamedKey::Backspace) => self.settings_backspace_filter(),
                Key::Named(NamedKey::Space) => self.settings_push_filter(" "),
                Key::Named(NamedKey::ArrowDown) => self.settings_move(1),
                Key::Named(NamedKey::ArrowUp) => self.settings_move(-1),
                Key::Named(NamedKey::Tab) => self.settings_toggle_tab(),
                Key::Character(chars) if !mods.alt_key() && !mods.super_key() => {
                    self.settings_push_filter(text.unwrap_or(chars.as_str()));
                }
                _ => {}
            }
            return true;
        }
        match logical {
            Key::Named(NamedKey::Tab) => self.settings_toggle_tab(),
            Key::Named(NamedKey::ArrowDown) => self.settings_move(1),
            Key::Named(NamedKey::ArrowUp) => self.settings_move(-1),
            Key::Named(NamedKey::PageDown) => self.settings_move(10),
            Key::Named(NamedKey::PageUp) => self.settings_move(-10),
            Key::Named(NamedKey::ArrowLeft) => self.settings_adjust_selected(-1),
            Key::Named(NamedKey::ArrowRight) => self.settings_adjust_selected(1),
            Key::Named(NamedKey::Enter) => self.settings_activate_selected(),
            Key::Named(NamedKey::Delete) => {
                if tab == SettingsTab::Keys {
                    self.settings_reset_selected_action();
                }
            }
            Key::Character(chars) if chars.as_str() == "/" => self.settings_toggle_search(),
            _ => {}
        }
        true
    }
}
