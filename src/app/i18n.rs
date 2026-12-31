// SPDX-License-Identifier: GPL-3.0-or-later

//! Translation helpers bound to the app language.

use crate::i18n::{Language, format, text};

use super::state::CorvusApp;

impl CorvusApp {
    /// Returns a localized string for `key` in the active language.
    #[must_use]
    pub fn tr(&self, key: &str) -> &'static str {
        text(self.language, key)
    }

    /// Returns a localized template with `{name}` placeholders replaced.
    #[must_use]
    pub fn trf(&self, key: &str, args: &[(&str, &str)]) -> String {
        format(self.language, key, args)
    }

    /// Returns the active language.
    #[must_use]
    pub const fn language(&self) -> Language {
        self.language
    }

    /// Sets the active language (used when config reloads).
    pub fn set_language(&mut self, language: Language) {
        if self.language != language {
            self.language = language;
            self.dirty = true;
        }
    }
}
