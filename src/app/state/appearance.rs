// SPDX-License-Identifier: GPL-3.0-or-later

//! Host appearance polling and hot re-evaluation of auto themes.

use crate::app::state::CorvusApp;
use crate::platform::{SystemAppearance, detect_system_appearance};

impl CorvusApp {
    /// Applies a simulated or host-detected appearance, repainting if changed.
    pub fn set_system_appearance(&mut self, appearance: SystemAppearance) {
        if self.appearance == appearance {
            return;
        }
        self.appearance = appearance;
        self.apply_theme();
    }

    /// Re-detects the OS appearance on startup/focus and applies changes.
    pub fn poll_system_appearance(&mut self) {
        let detected = detect_system_appearance();
        self.set_system_appearance(detected);
        let contrast = crate::platform::detect_high_contrast();
        self.set_system_high_contrast(contrast);
    }
}

impl CorvusApp {
    /// Toggles host fullscreen window state.
    pub fn toggle_fullscreen(&mut self) {
        self.fullscreen = !self.fullscreen;
        self.dirty = true;
    }

    /// Toggles zen mode (hides chrome, keeps panes and shortcuts).
    pub fn toggle_zen(&mut self) {
        self.zen = !self.zen;
        self.dirty = true;
    }

    /// Applies an OS high-contrast signal and repaints.
    pub fn set_system_high_contrast(&mut self, enabled: bool) {
        if self.system_high_contrast == enabled {
            return;
        }
        self.system_high_contrast = enabled;
        self.apply_theme();
    }
}
