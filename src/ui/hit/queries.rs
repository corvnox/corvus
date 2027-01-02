// SPDX-License-Identifier: GPL-3.0-or-later

//! Hit-map lookup helpers for overlays, rows and modal controls.
#![allow(missing_docs)]

use super::map::HitMap;
use super::types::ModalHit;

impl HitMap {
    #[must_use]
    pub fn modal_at(&self, x: i32, y: i32) -> Option<&ModalHit> {
        self.modal
            .iter()
            .find(|(rect, _)| rect.contains(x, y))
            .map(|(_, hit)| hit)
    }

    #[must_use]
    pub fn palette_at(&self, x: i32, y: i32) -> Option<usize> {
        self.palette_rows
            .iter()
            .position(|rect| rect.contains(x, y))
            .map(|index| index + self.palette_offset)
    }

    #[must_use]
    pub fn context_at(&self, x: i32, y: i32) -> Option<usize> {
        self.context_rows
            .iter()
            .position(|rect| rect.contains(x, y))
            .map(|index| index + self.context_offset)
    }

    #[must_use]
    pub fn welcome_row_at(&self, x: i32, y: i32) -> Option<usize> {
        self.welcome_rows
            .iter()
            .position(|rect| rect.contains(x, y))
            .map(|index| index + self.welcome_offset)
    }

    #[must_use]
    pub fn layouts_row_at(&self, x: i32, y: i32) -> Option<usize> {
        self.layouts_rows
            .iter()
            .position(|rect| rect.contains(x, y))
            .map(|index| index + self.layouts_offset)
    }

    #[must_use]
    pub fn detached_row_at(&self, x: i32, y: i32) -> Option<usize> {
        self.detached_rows
            .iter()
            .position(|rect| rect.contains(x, y))
            .map(|index| index + self.detached_offset)
    }

    #[must_use]
    pub fn settings_row_at(&self, x: i32, y: i32) -> Option<usize> {
        self.settings_rows
            .iter()
            .position(|rect| rect.contains(x, y))
            .map(|index| index + self.settings_offset)
    }

    #[must_use]
    pub fn file_row_at(&self, x: i32, y: i32) -> Option<usize> {
        self.file_rows
            .iter()
            .position(|rect| rect.contains(x, y))
            .map(|index| index + self.file_offset)
    }
}
