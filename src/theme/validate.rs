// SPDX-License-Identifier: GPL-3.0-or-later

//! Strict `#rrggbb` hex color parsing for config and theme tokens.

/// Parses a strict `#rrggbb` color into RGB channels.
#[must_use]
pub fn parse_hex(input: &str) -> Option<[u8; 3]> {
    let bytes = input.as_bytes();
    if bytes.len() != 7 || bytes[0] != b'#' {
        return None;
    }
    let pair = |index: usize| -> Option<u8> {
        let text = input.get(index..index + 2)?;
        u8::from_str_radix(text, 16).ok()
    };
    Some([pair(1)?, pair(3)?, pair(5)?])
}

/// Whether `input` is a valid `#rrggbb` color.
#[must_use]
pub fn is_valid_hex(input: &str) -> bool {
    parse_hex(input).is_some()
}
