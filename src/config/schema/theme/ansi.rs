// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme mode base preset and ANSI override helpers.

use super::model::ThemeConfig;

impl ThemeConfig {
    /// Effective base preset for the current mode (unknown appearance fallback).
    #[must_use]
    pub fn base_preset(&self) -> crate::theme::ThemePreset {
        match self.mode {
            None => self.preset,
            Some(crate::theme::ThemeMode::Dark) => self.dark_preset,
            Some(crate::theme::ThemeMode::Light) => self.light_preset,
            Some(crate::theme::ThemeMode::Auto) => self.dark_preset,
        }
    }

    /// Effective ANSI color hex for `index` (override or base preset).
    #[must_use]
    pub fn ansi_value(&self, index: usize) -> String {
        let spec = self.base_preset().spec();
        self.ansi
            .get(&index.to_string())
            .map(String::as_str)
            .unwrap_or_else(|| spec.ansi.get(index).copied().unwrap_or("#000000"))
            .to_owned()
    }

    /// Sets an ANSI color override; empty clears it back to the preset.
    pub fn set_ansi(&mut self, index: usize, value: &str) -> Result<(), String> {
        if index >= 16 {
            return Err(String::from("unknown ansi index"));
        }
        let key = index.to_string();
        let trimmed = value.trim();
        if trimmed.is_empty() {
            self.ansi.remove(&key);
        } else {
            self.ansi.insert(key, trimmed.to_ascii_lowercase());
        }
        Ok(())
    }
}
