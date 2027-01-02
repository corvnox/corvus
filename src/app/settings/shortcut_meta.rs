// SPDX-License-Identifier: GPL-3.0-or-later

//! Shortcut labels, filtered keymap rows and entry counts.

use crate::config::ShortcutsConfig;
use crate::i18n::{Language, text};

/// Shortcut field label keys in `ShortcutsConfig::entries` order.
pub(super) const SHORTCUT_LABELS: [&str; 30] = [
    crate::i18n::keys::chrome::PALETTE_CMD_NEW_WORKSPACE,
    crate::i18n::keys::chrome::PALETTE_CMD_CLOSE_WORKSPACE,
    crate::i18n::keys::chrome::PALETTE_CMD_NEXT_WORKSPACE,
    crate::i18n::keys::chrome::PALETTE_CMD_PREV_WORKSPACE,
    crate::i18n::keys::chrome::PALETTE_CMD_NEW_TAB,
    crate::i18n::keys::chrome::PALETTE_CMD_CLOSE_TAB,
    crate::i18n::keys::chrome::PALETTE_CMD_NEXT_TAB,
    crate::i18n::keys::chrome::PALETTE_CMD_PREV_TAB,
    crate::i18n::keys::chrome::PALETTE_CMD_SPLIT_RIGHT,
    crate::i18n::keys::chrome::PALETTE_CMD_SPLIT_DOWN,
    crate::i18n::keys::chrome::PALETTE_CMD_CLOSE_PANE,
    crate::i18n::keys::chrome::PALETTE_CMD_NEXT_PANE,
    crate::i18n::keys::chrome::PALETTE_CMD_PREV_PANE,
    crate::i18n::keys::chrome::PALETTE_CMD_TOGGLE_SIDEBAR,
    crate::i18n::keys::chrome::PALETTE_CMD_THEMES,
    crate::i18n::keys::chrome::PALETTE_CMD_PALETTE,
    crate::i18n::keys::chrome::PALETTE_CMD_ZOOM,
    crate::i18n::keys::chrome::PALETTE_CMD_PASTE,
    crate::i18n::keys::chrome::PALETTE_CMD_COPY_SELECTION,
    crate::i18n::keys::chrome::PALETTE_CMD_COPY_MODE,
    crate::i18n::keys::chrome::PALETTE_CMD_SEARCH,
    crate::i18n::keys::chrome::PALETTE_CMD_QUICK_OPEN,
    crate::i18n::keys::chrome::PALETTE_CMD_FILES,
    crate::i18n::keys::chrome::PALETTE_CMD_LAUNCHER,
    crate::i18n::keys::chrome::PALETTE_CMD_SETTINGS,
    crate::i18n::keys::chrome::PALETTE_CMD_KEYMAP,
    crate::i18n::keys::chrome::PALETTE_CMD_WELCOME,
    crate::i18n::keys::chrome::PALETTE_CMD_FULLSCREEN,
    crate::i18n::keys::chrome::PALETTE_CMD_ZEN,
    crate::i18n::keys::chrome::PALETTE_CMD_QUIT,
];

/// Localized label for one shortcut entry index.
#[must_use]
pub fn shortcut_label(lang: Language, index: usize) -> &'static str {
    SHORTCUT_LABELS.get(index).map_or("", |key| text(lang, key))
}

/// Shortcut entry indices filtered by label/field/chord substring.
#[must_use]
pub fn filtered_keys(lang: Language, filter: &str, shortcuts: &ShortcutsConfig) -> Vec<usize> {
    let needle = filter.trim().to_ascii_lowercase();
    (0..SHORTCUT_LABELS.len())
        .filter(|index| {
            if needle.is_empty() {
                return true;
            }
            let label = shortcut_label(lang, *index).to_ascii_lowercase();
            let chord = shortcuts.entry(*index).unwrap_or("").to_ascii_lowercase();
            let field = shortcuts
                .entries()
                .get(*index)
                .map(|(name, _)| name.to_ascii_lowercase())
                .unwrap_or_default();
            label.contains(&needle) || chord.contains(&needle) || field.contains(&needle)
        })
        .collect()
}
