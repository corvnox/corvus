// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded clipboard writes and copy notices for the text layer.

use crate::app::state::CorvusApp;
use crate::i18n::keys;

/// Maximum bytes copied from a terminal selection (64 KiB).
pub const MAX_COPY_BYTES: usize = 64 * 1024;

impl CorvusApp {
    /// Copies bounded text and sets a localized notice.
    pub fn finish_copy(&mut self, text: Option<String>) {
        let Some(text) = text.filter(|text| !text.is_empty()) else {
            self.notice = Some(self.tr(keys::text::COPY_EMPTY).to_owned());
            self.dirty = true;
            return;
        };
        let bounded = truncate_utf8(&text, MAX_COPY_BYTES);
        let copied = arboard::Clipboard::new()
            .and_then(|mut clipboard| clipboard.set_text(bounded.to_owned()))
            .is_ok();
        self.notice = Some(
            self.tr(if copied {
                keys::text::COPY_COPIED
            } else {
                keys::notice::NOTICE_COPY_FAILED
            })
            .to_owned(),
        );
        self.dirty = true;
    }
}

fn truncate_utf8(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let mut end = max;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}
