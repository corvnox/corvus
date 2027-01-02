// SPDX-License-Identifier: GPL-3.0-or-later

//! Shortcut validation and runtime matching.

use winit::keyboard::{Key, ModifiersState};

use super::super::error::ConfigError;
use super::super::schema::ShortcutsConfig;
use super::keys::event_key;
use super::parse::{chord_key, parse_chord};
use crate::platform;

/// Builds a canonical chord string from a key event and modifiers.
#[must_use]
pub(crate) fn chord_from_key(logical: &Key, mods: ModifiersState) -> Option<String> {
    let key = event_key(logical)?;
    let mut parts: Vec<&str> = Vec::new();
    if mods.control_key() {
        parts.push("Ctrl");
    }
    if mods.shift_key() {
        parts.push("Shift");
    }
    if mods.alt_key() {
        parts.push("Alt");
    }
    if mods.super_key() {
        parts.push("Super");
    }
    parts.push(&key);
    let chord = parts.join("+");
    (chord.len() <= 64).then_some(chord)
}

/// Validates shortcuts and returns a string error for UI display.
pub(crate) fn validate_shortcuts_error(shortcuts: &ShortcutsConfig) -> Result<(), String> {
    validate_shortcuts(shortcuts).map_err(|error| error.to_string())
}

/// Validates syntax and duplicate-chord conflicts in shortcut config.
pub fn validate_shortcuts(shortcuts: &ShortcutsConfig) -> Result<(), ConfigError> {
    let mut seen: Vec<(String, &'static str)> = Vec::new();
    for (name, raw) in shortcuts.entries() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some(chord) = parse_chord(trimmed) else {
            return Err(ConfigError::new(format!("shortcuts.{name} is invalid")));
        };
        let canonical = chord_key(&chord);
        if let Some((_, other)) = seen.iter().find(|(key, _)| key == &canonical) {
            return Err(ConfigError::new(format!(
                "shortcuts.{name} conflicts with shortcuts.{other}"
            )));
        }
        seen.push((canonical, name));
    }
    Ok(())
}

/// Matches a key event against a configured chord string.
#[must_use]
pub fn matches(raw: &str, logical: &Key, mods: ModifiersState) -> Option<bool> {
    let chord = parse_chord(raw)?;
    let key = event_key(logical)?;
    let primary = platform::modifiers_match(
        chord.ctrl,
        chord.alt,
        mods.control_key(),
        mods.alt_key(),
        mods.super_key(),
    );
    let sup = platform::host().primary_is_cmd() || mods.super_key() == chord.sup;
    Some(key == chord.key && primary && mods.shift_key() == chord.shift && sup)
}
