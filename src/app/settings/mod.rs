// SPDX-License-Identifier: GPL-3.0-or-later

//! General settings panel and keymap editor overlays.

mod actions;
mod adjust;
mod adjust_text;
mod apply;
mod capture;
mod filter;
mod inline_edit;
mod keys;
mod lifecycle;
mod model;
mod nav;
mod ops;
mod rows;
mod sections;
mod shortcut_meta;
mod value;

pub use model::{SettingsState, SettingsTab};
pub use rows::SettingRow;
pub use sections::filtered_general;
pub use shortcut_meta::{filtered_keys, shortcut_label};
pub use value::row_value;
