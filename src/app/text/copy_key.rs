// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard mapping for copy mode and copy-outcome extraction.

use corvnox_types::CellPos;
use window::workspace::copy_mode::{CopyKey, CopyOutcome};
use winit::keyboard::{Key, NamedKey};

use crate::app::state::CorvusApp;

impl CorvusApp {
    /// Handles one key while copy mode is active; captures the keyboard.
    pub fn copy_mode_key(&mut self, logical: &Key) -> bool {
        let Some(pane) = self.copy_mode_pane() else {
            return false;
        };
        let Some(key) = map_copy_key(logical) else {
            return true;
        };
        let page = self.runtimes.get(&pane).map(|r| r.rows).unwrap_or(1);
        let outcome = self.pane_text_mut(pane).copy_mode.handle(key, page);
        if let CopyOutcome::Copy(choice) = outcome {
            let mut selection = window::ui::Selection::new();
            selection.begin(CellPos::new(
                usize::from(choice.start.row),
                usize::from(choice.start.col),
            ));
            selection.update(CellPos::new(
                usize::from(choice.end.row),
                usize::from(choice.end.col),
            ));
            selection.finish();
            let text = self
                .runtimes
                .get(&pane)
                .and_then(|runtime| runtime.selection_text(&selection));
            self.finish_copy(text);
        }
        self.dirty = true;
        true
    }
}

fn map_copy_key(logical: &Key) -> Option<CopyKey> {
    match logical {
        Key::Named(NamedKey::ArrowLeft) => Some(CopyKey::CharLeft),
        Key::Named(NamedKey::ArrowRight) => Some(CopyKey::CharRight),
        Key::Named(NamedKey::ArrowUp) => Some(CopyKey::LineUp),
        Key::Named(NamedKey::ArrowDown) => Some(CopyKey::LineDown),
        Key::Named(NamedKey::PageUp) => Some(CopyKey::PageUp),
        Key::Named(NamedKey::PageDown) => Some(CopyKey::PageDown),
        Key::Named(NamedKey::Home) => Some(CopyKey::LineStart),
        Key::Named(NamedKey::End) => Some(CopyKey::LineEnd),
        Key::Named(NamedKey::Space) => Some(CopyKey::ToggleExtend),
        Key::Named(NamedKey::Enter) => Some(CopyKey::Copy),
        Key::Named(NamedKey::Escape) => Some(CopyKey::Exit),
        Key::Character(chars) => match chars.as_str() {
            "h" => Some(CopyKey::CharLeft),
            "l" => Some(CopyKey::CharRight),
            "k" => Some(CopyKey::LineUp),
            "j" => Some(CopyKey::LineDown),
            "b" => Some(CopyKey::PageUp),
            "f" => Some(CopyKey::PageDown),
            "0" => Some(CopyKey::LineStart),
            "$" => Some(CopyKey::LineEnd),
            "g" => Some(CopyKey::Top),
            "G" => Some(CopyKey::Bottom),
            "v" => Some(CopyKey::ToggleExtend),
            "y" => Some(CopyKey::Copy),
            "q" => Some(CopyKey::Exit),
            _ => None,
        },
        _ => None,
    }
}
