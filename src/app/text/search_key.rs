// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard routing for the inline scrollback search overlay.

use window::ui::{SearchDirection, SearchOption};
use winit::keyboard::{Key, ModifiersState, NamedKey};

use crate::app::state::CorvusApp;
use crate::model::ids::PaneId;

impl CorvusApp {
    /// Routes one key to the open search overlay; consumes all keys while open.
    pub fn search_key(
        &mut self,
        logical: &Key,
        text: Option<&str>,
        mods: ModifiersState,
        escape: bool,
    ) -> bool {
        let Some(pane) = self.search_pane() else {
            return false;
        };
        if escape {
            self.close_search();
            return true;
        }
        match logical {
            Key::Named(NamedKey::Enter) => {
                let direction = if mods.shift_key() {
                    SearchDirection::Older
                } else {
                    SearchDirection::Newer
                };
                self.search_navigate(pane, direction);
            }
            Key::Named(NamedKey::ArrowDown) => self.search_navigate(pane, SearchDirection::Newer),
            Key::Named(NamedKey::ArrowUp) => self.search_navigate(pane, SearchDirection::Older),
            Key::Named(NamedKey::Backspace) => {
                if let Some(state) = self.text.panes.get_mut(&pane) {
                    state.search.backspace();
                }
                self.dirty = true;
            }
            Key::Named(NamedKey::Tab) => {
                let option = if mods.shift_key() {
                    SearchOption::CaseSensitive
                } else {
                    SearchOption::WholeWord
                };
                self.search_toggle(pane, option);
            }
            Key::Character(chars) if mods.alt_key() => {
                match chars.as_str().to_ascii_lowercase().as_str() {
                    "c" => self.search_toggle(pane, SearchOption::CaseSensitive),
                    "w" => self.search_toggle(pane, SearchOption::WholeWord),
                    _ => {}
                }
            }
            Key::Character(chars) if !mods.control_key() && !mods.super_key() => {
                let input = text.unwrap_or(chars.as_str());
                if let Some(state) = self.text.panes.get_mut(&pane) {
                    state.search.append(input);
                }
                self.dirty = true;
            }
            _ => {}
        }
        true
    }

    fn search_toggle(&mut self, pane: PaneId, option: SearchOption) {
        if let Some(state) = self.text.panes.get_mut(&pane) {
            state.search.toggle(option);
        }
        self.dirty = true;
    }

    fn search_navigate(&mut self, pane: PaneId, direction: SearchDirection) {
        if let (Some(state), Some(runtime)) =
            (self.text.panes.get_mut(&pane), self.runtimes.get_mut(&pane))
        {
            runtime.search_navigate(&mut state.search, direction);
        }
        self.dirty = true;
    }
}
