// SPDX-License-Identifier: GPL-3.0-or-later

//! WCAG contrast ratio helpers shared by tests and the theme panel.

use corvnox_types::Rgb8;

fn channel(value: u8) -> f64 {
    let c = f64::from(value) / 255.0;
    if c <= 0.039_28 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Relative luminance of an RGB color.
#[must_use]
pub fn luminance(rgb: Rgb8) -> f64 {
    0.2126 * channel(rgb.r) + 0.7152 * channel(rgb.g) + 0.0722 * channel(rgb.b)
}

/// WCAG contrast ratio between two opaque colors (>= 1.0).
#[must_use]
pub fn contrast_ratio(a: Rgb8, b: Rgb8) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Whether text contrast meets WCAG AA (>= 4.5:1).
#[must_use]
pub fn text_ok(a: Rgb8, b: Rgb8) -> bool {
    contrast_ratio(a, b) >= 4.5
}

/// Whether indicator/focus contrast meets WCAG AA (>= 3.0:1).
#[must_use]
pub fn indicator_ok(a: Rgb8, b: Rgb8) -> bool {
    contrast_ratio(a, b) >= 3.0
}
