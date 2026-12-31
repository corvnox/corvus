// SPDX-License-Identifier: GPL-3.0-or-later

//! Text wrapping for modal body copy.

use window::ui::UiFont;

/// Wraps text into lines that fit `max_width` pixels, bounded to 48 lines.
pub(crate) fn wrap_lines(font: &mut UiFont, text: &str, max_width: u32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_owned()
        } else {
            format!("{current} {word}")
        };
        if font.measure(&candidate) <= max_width || current.is_empty() {
            current = candidate;
        } else {
            lines.push(std::mem::take(&mut current));
            current = word.to_owned();
            if lines.len() >= 48 {
                return lines;
            }
        }
    }
    if !current.is_empty() && lines.len() < 48 {
        lines.push(current);
    }
    lines
}
