// SPDX-License-Identifier: GPL-3.0-or-later

//! Parsing shortcut chord strings into normalized chords.

use super::keys::normalize_key;

/// Parsed shortcut chord with normalized key name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chord {
    /// Ctrl modifier.
    pub ctrl: bool,
    /// Shift modifier.
    pub shift: bool,
    /// Alt modifier.
    pub alt: bool,
    /// Super/Command modifier.
    pub sup: bool,
    /// Normalized key name (`N`, `Tab`, `[`).
    pub key: String,
}

/// Parses a chord string like `Ctrl+Shift+N` or `F6`.
pub fn parse_chord(raw: &str) -> Option<Chord> {
    let text = raw.trim();
    if text.is_empty() || text.ends_with('+') {
        return None;
    }
    let mut chord = Chord {
        ctrl: false,
        shift: false,
        alt: false,
        sup: false,
        key: String::new(),
    };
    let mut parts: Vec<&str> = text
        .split('+')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    let key = parts.pop()?;
    if key.len() > 12 || key.chars().any(char::is_control) {
        return None;
    }
    for part in parts {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" if !chord.ctrl => chord.ctrl = true,
            "shift" if !chord.shift => chord.shift = true,
            "alt" | "option" if !chord.alt => chord.alt = true,
            "super" | "meta" | "cmd" if !chord.sup => chord.sup = true,
            _ => return None,
        }
    }
    chord.key = normalize_key(key)?;
    Some(chord)
}

pub(super) fn chord_key(chord: &Chord) -> String {
    let mut out = String::new();
    if chord.ctrl {
        out.push_str("C+");
    }
    if chord.shift {
        out.push_str("S+");
    }
    if chord.alt {
        out.push_str("A+");
    }
    if chord.sup {
        out.push_str("M+");
    }
    out.push_str(&chord.key);
    out
}
