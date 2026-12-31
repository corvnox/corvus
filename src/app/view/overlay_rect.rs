// SPDX-License-Identifier: GPL-3.0-or-later

//! Overlay rectangle lookup helper used by smoke verification.

use crate::geometry::Rect;

use super::super::state::CorvusApp;
use super::overlay::drag_overlay;

impl CorvusApp {
    /// Overlay rectangle for the active drag when present (smoke evidence).
    #[must_use]
    pub(crate) fn drag_overlay_rect(&self) -> Option<Rect> {
        drag_overlay(self).map(|overlay| overlay.rect)
    }
}
