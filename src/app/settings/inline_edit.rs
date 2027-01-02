// SPDX-License-Identifier: GPL-3.0-or-later

//! Inline font family text editing inside the settings panel.

use winit::keyboard::{Key, ModifiersState, NamedKey};

use crate::app::state::CorvusApp;

use super::adjust_text::apply_family;

impl CorvusApp {
    /// Handles a key while inline font family editing is active.
    pub fn settings_edit_input(
        &mut self,
        logical: &Key,
        text: Option<&str>,
        mods: ModifiersState,
        escape: bool,
    ) -> bool {
        let Some(state) = self.settings.as_ref() else {
            return false;
        };
        if state.editing.is_none() {
            return false;
        }
        if escape {
            if let Some(state) = self.settings.as_mut() {
                state.editing = None;
            }
            self.dirty = true;
            return true;
        }
        if matches!(logical, Key::Named(NamedKey::Enter)) {
            let buffer = self
                .settings
                .as_ref()
                .and_then(|state| state.editing.clone())
                .unwrap_or_default();
            let mut working = self
                .settings
                .as_ref()
                .map(|state| state.working.clone())
                .unwrap_or_default();
            match apply_family(&mut working, &buffer) {
                Ok(()) => {
                    if let Some(state) = self.settings.as_mut() {
                        state.working = working;
                        state.editing = None;
                        state.error = None;
                    }
                    self.apply_live_config();
                }
                Err(error) => {
                    if let Some(state) = self.settings.as_mut() {
                        state.editing = None;
                    }
                    self.set_settings_error(error);
                }
            }
            return true;
        }
        if matches!(logical, Key::Named(NamedKey::Backspace)) {
            if let Some(state) = self.settings.as_mut()
                && let Some(buffer) = state.editing.as_mut()
            {
                buffer.pop();
            }
            self.dirty = true;
            return true;
        }
        if matches!(logical, Key::Named(NamedKey::Space)) {
            self.settings_edit_push(' ');
            return true;
        }
        if let Key::Character(chars) = logical
            && !mods.control_key()
            && !mods.super_key()
            && !mods.alt_key()
        {
            for ch in text.unwrap_or(chars.as_str()).chars() {
                self.settings_edit_push(ch);
            }
        }
        true
    }

    fn settings_edit_push(&mut self, ch: char) {
        if ch.is_control() {
            return;
        }
        if let Some(state) = self.settings.as_mut()
            && let Some(buffer) = state.editing.as_mut()
            && buffer.chars().count() < 128
        {
            buffer.push(ch);
            self.dirty = true;
        }
    }
}
