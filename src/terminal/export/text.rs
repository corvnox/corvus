// SPDX-License-Identifier: GPL-3.0-or-later

//! Extracting sanitized scrollback plus active rows as bounded text.

use corvnox_session::Pane;

/// Maximum exported scrollback bytes.
pub const MAX_EXPORT_BYTES: usize = 256 * 1024;

/// Extracts scrollback + active rows as bounded plain text.
#[must_use]
pub fn export_text(pane: &Pane) -> (String, bool) {
    let screen = pane.screen();
    let mut out = String::new();
    let mut truncated = false;
    let history = screen.scrollback_len();
    let active_rows = screen.size().rows;
    for index in 0..history {
        if append_line(&mut out, &screen.scrollback_row_text(index)) {
            truncated = true;
            break;
        }
    }
    if !truncated {
        for row in 0..active_rows {
            if append_line(&mut out, &screen.row_text(row)) {
                truncated = true;
                break;
            }
        }
    }
    (out, truncated)
}

fn append_line(out: &mut String, raw: &str) -> bool {
    let clean: String = raw.chars().filter(|ch| !is_unsafe(*ch)).collect();
    let clean = clean.trim_end();
    if out.len().saturating_add(clean.len() + 1) > MAX_EXPORT_BYTES {
        return true;
    }
    out.push_str(clean);
    out.push('\n');
    false
}

fn is_unsafe(ch: char) -> bool {
    let code = ch as u32;
    (ch.is_control() && ch != '\t')
        || matches!(code, 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F | 0xFEFF)
}
