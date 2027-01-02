// SPDX-License-Identifier: GPL-3.0-or-later

//! Tooltip paint data anchored to a hovered chrome control.

use crate::geometry::Rect;

/// One visual tooltip anchored below/above a control.
pub struct TooltipView {
    /// Localized tooltip text (sanitized, bounded).
    pub text: String,
    /// Anchor control rectangle in physical pixels.
    pub anchor: Rect,
}
