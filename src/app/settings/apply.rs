// SPDX-License-Identifier: GPL-3.0-or-later

//! Applying a working config to the live app (theme, fonts, language, ssh).

use crate::app::state::CorvusApp;
use crate::config::CorvusConfig;
use crate::terminal::TerminalMetrics;
use crate::theme::ResolvedTheme;
use crate::ui::fonts::UiFonts;

impl CorvusApp {
    /// Applies `config` live and invalidates terminal surfaces.
    pub fn apply_config_value(&mut self, config: CorvusConfig) {
        self.config = config;
        let locale = std::env::var("LC_ALL")
            .or_else(|_| std::env::var("LC_MESSAGES"))
            .or_else(|_| std::env::var("LANG"))
            .ok();
        self.language = self.config.language.resolve(locale.as_deref());
        self.theme = ResolvedTheme::resolve_with_appearance(&self.config.theme, self.appearance);
        self.metrics = TerminalMetrics::from_config(&self.config, self.scale);
        self.fonts = UiFonts::new(self.scale);
        self.refresh_ssh();
        self.invalidate_surfaces();
        self.dirty = true;
    }

    /// Applies the open settings working config live.
    pub fn apply_live_config(&mut self) {
        let Some(working) = self.settings.as_ref().map(|state| state.working.clone()) else {
            return;
        };
        self.apply_config_value(working);
    }
}
