// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility nodes for modals, palette, context menus and notices.

mod modal;
mod palette;

use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;

use super::super::model::A11yNode;

pub(crate) fn push_overlays(nodes: &mut Vec<A11yNode>, model: &ChromeModel, hit: &HitMap) {
    modal::push_modal(nodes, model, hit);
    palette::push_palette_and_context(nodes, model, hit);
}
