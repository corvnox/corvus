// SPDX-License-Identifier: GPL-3.0-or-later

//! Short ease-out motion helpers honoring reduced motion.

/// Motion duration for hover/pressed feedback in milliseconds.
pub const HOVER_MS: f32 = 120.0;
/// Motion duration for overlay fade/translate in milliseconds.
pub const OVERLAY_MS: f32 = 150.0;
/// Motion duration for chevron rotation in milliseconds.
pub const CHEVRON_MS: f32 = 120.0;
/// Motion duration for drag/toast feedback in milliseconds.
pub const FEEDBACK_MS: f32 = 160.0;

/// Ease-out cubic curve.
#[must_use]
pub fn ease_out(phase: f32) -> f32 {
    let p = phase.clamp(0.0, 1.0);
    1.0 - (1.0 - p).powi(3)
}

/// Whether reduced motion is active for the given config flags.
#[must_use]
pub fn reduced(respect: bool, reduced: bool) -> bool {
    respect && reduced
}

/// Computes a 0..=1 eased animation phase from elapsed milliseconds.
#[must_use]
pub fn phase(elapsed_ms: f32, duration_ms: f32, is_reduced: bool) -> f32 {
    if is_reduced || duration_ms <= 0.0 || !elapsed_ms.is_finite() {
        return 1.0;
    }
    if elapsed_ms <= 0.0 {
        return 0.0;
    }
    ease_out((elapsed_ms / duration_ms).clamp(0.0, 1.0))
}

/// Interpolates a boolean toggle phase between `from` and `to`.
#[must_use]
pub fn toggle_phase(from: bool, to: bool, elapsed_ms: f32, is_reduced: bool) -> f32 {
    let t = phase(elapsed_ms, CHEVRON_MS, is_reduced);
    let a = if from { 1.0 } else { 0.0 };
    let b = if to { 1.0 } else { 0.0 };
    a + (b - a) * t
}
