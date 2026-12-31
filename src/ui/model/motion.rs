// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-frame motion values computed by the app and consumed by paint.

/// Motion frame phase values (already eased and reduced-motion aware).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionFrame {
    /// Whether reduced motion is active.
    pub reduced: bool,
    /// Overlay fade/translate phase 0..=1.
    pub overlay: f32,
    /// Hover background phase 0..=1.
    pub hover: f32,
    /// Drag feedback phase 0..=1.
    pub drag: f32,
    /// Toast fade phase 0..=1.
    pub notice: f32,
}
