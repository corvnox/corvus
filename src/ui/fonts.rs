// SPDX-License-Identifier: GPL-3.0-or-later

//! System UI fonts for Corvus chrome, sized for the current DPI scale.

use window::ui::UiFont;

/// Font set used for title, body and small UI text.
pub struct UiFonts {
    /// Tab/heading font.
    pub title: UiFont,
    /// Sidebar and form body font.
    pub body: UiFont,
    /// Small labels and status text.
    pub small: UiFont,
    /// Monospace font for file previews and paths.
    pub mono: UiFont,
}

impl UiFonts {
    /// Loads system UI fonts for the given scale factor.
    #[must_use]
    pub fn new(scale: f64) -> Self {
        Self {
            title: UiFont::system(12.5, scale),
            body: UiFont::system(12.0, scale),
            small: UiFont::system(10.0, scale),
            mono: UiFont::monospace(11.5, scale),
        }
    }
}
