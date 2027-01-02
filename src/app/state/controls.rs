// SPDX-License-Identifier: GPL-3.0-or-later

//! Scale, theme, SSH refresh and modal opening controls.

use std::path::PathBuf;

use crate::ssh::ssh_visible;
use crate::terminal::TerminalMetrics;
use crate::theme::ResolvedTheme;
use crate::ui::fonts::UiFonts;

use super::super::modal::{ModalState, ssh_modal};
use super::super::state::CorvusApp;

impl CorvusApp {
    /// Rebuilds font metrics and renderer options for a new DPI scale.
    pub fn set_scale(&mut self, scale: f64) {
        if !scale.is_finite() || scale <= 0.0 || (scale - self.scale).abs() < f64::EPSILON {
            return;
        }
        self.scale = scale;
        self.metrics = TerminalMetrics::from_config(&self.config, scale);
        self.fonts = UiFonts::new(scale);
        self.invalidate_surfaces();
        self.dirty = true;
    }

    /// Re-resolves the theme from config tokens and invalidates surfaces.
    pub fn apply_theme(&mut self) {
        self.theme = ResolvedTheme::resolve_with_appearance(&self.config.theme, self.appearance);
        if self.system_high_contrast {
            self.theme.high_contrast = true;
        }
        self.metrics.set_options(&self.config);
        self.invalidate_surfaces();
        self.dirty = true;
    }

    /// Reloads SSH profiles and updates sidebar visibility/helper status.
    pub fn refresh_ssh(&mut self) {
        self.ssh = self.ssh_store.collection(&self.config.ssh);
        let helper = self.ssh.helper.as_ref().map(PathBuf::from);
        self.sidebar.ssh_available =
            ssh_visible(&self.config.ssh, self.ssh.profiles.len(), helper.as_deref());
        self.sidebar.ssh_helper = self.ssh.helper.clone();
        self.dirty = true;
    }

    /// Returns the theme currently displayed (working theme during live preview).
    #[must_use]
    pub fn display_theme(&self) -> ResolvedTheme {
        match &self.modal {
            Some(ModalState::Theme(state)) => {
                let mut theme =
                    ResolvedTheme::resolve_with_appearance(&state.working, self.appearance);
                if self.system_high_contrast {
                    theme.high_contrast = true;
                }
                theme
            }
            _ => self.theme,
        }
    }

    /// Marks every pane surface for re-render (config/theme/font changes).
    pub fn invalidate_surfaces(&mut self) {
        for runtime in self.runtimes.values_mut() {
            runtime.surface_dirty = true;
        }
    }

    /// Opens the SSH manager modal.
    pub fn open_ssh(&mut self) {
        self.context = None;
        self.palette = None;
        self.welcome = None;
        self.layouts_panel = None;
        self.detached = None;
        self.modal = Some(ssh_modal());
        self.dirty = true;
    }
}
