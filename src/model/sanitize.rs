// SPDX-License-Identifier: GPL-3.0-or-later

//! Text sanitization for untrusted titles, labels, paths and profile fields.

/// Characters rejected or stripped from terminal-originated text.
fn is_unsafe_char(ch: char) -> bool {
    let code = ch as u32;
    ch.is_control()
        || matches!(
            code,
            0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F | 0xFEFF
        )
}

/// Strips control/bidi/zero-width characters, collapses whitespace and caps
/// the result at `max_chars` characters. Returns `None` when empty.
#[must_use]
pub fn sanitize_text(input: &str, max_chars: usize) -> Option<String> {
    let mut out = String::new();
    let mut count = 0usize;
    let mut pending_space = false;
    for ch in input.chars() {
        if is_unsafe_char(ch) {
            continue;
        }
        if ch.is_whitespace() {
            pending_space = !out.is_empty();
            continue;
        }
        if pending_space {
            if count >= max_chars {
                break;
            }
            out.push(' ');
            count += 1;
            pending_space = false;
        }
        if count >= max_chars {
            break;
        }
        out.push(ch);
        count += 1;
    }
    let trimmed = out.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// Sanitizes text or returns a fallback when nothing safe remains.
#[must_use]
pub fn sanitize_or(input: &str, max_chars: usize, fallback: &str) -> String {
    sanitize_text(input, max_chars).unwrap_or_else(|| fallback.to_owned())
}

/// Whether a string contains only printable non-control characters.
#[must_use]
pub fn is_printable_text(input: &str) -> bool {
    !input.is_empty() && !input.chars().any(is_unsafe_char)
}
