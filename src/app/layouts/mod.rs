// SPDX-License-Identifier: GPL-3.0-or-later

//! Saved workspace layouts: save, restore and delete validated snapshots.

mod manage;
mod panel_actions;
mod panel_edit;
mod panel_keys;
mod panel_model;
mod panel_ops;
mod panel_preview;
mod restore;
mod save;

pub use panel_model::LayoutsPanelState;
pub use panel_preview::layout_preview;
