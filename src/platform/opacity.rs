// SPDX-License-Identifier: GPL-3.0-or-later

//! Reduced-transparency signal and effective window opacity fallback.

use crate::theme::{BackgroundMode, ResolvedTheme};

/// Whether the host/compositor requests reduced transparency.
#[must_use]
pub fn reduced_transparency() -> bool {
    let value = std::env::var("CORVUS_REDUCED_TRANSPARENCY").unwrap_or_default();
    matches!(value.as_str(), "1" | "true" | "yes" | "on")
}

/// Effective background opacity honoring reduced transparency fallback.
#[must_use]
pub fn effective_opacity(theme: ResolvedTheme) -> f32 {
    effective_opacity_with(theme, reduced_transparency())
}

/// Effective background opacity with an explicit reduced-transparency flag.
#[must_use]
pub fn effective_opacity_with(theme: ResolvedTheme, reduced: bool) -> f32 {
    if reduced {
        return 1.0;
    }
    if theme.opacity.is_finite() {
        theme.opacity.clamp(0.2, 1.0)
    } else {
        1.0
    }
}

/// Whether a background mode requests layered transparency.
#[must_use]
pub fn transparent_request(theme: ResolvedTheme) -> bool {
    !theme.high_contrast
        && !reduced_transparency()
        && theme.opacity < 1.0
        && !matches!(theme.background_mode, BackgroundMode::Solid)
}
