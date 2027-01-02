// SPDX-License-Identifier: GPL-3.0-or-later

//! Minimalist top workspace tab bar painting.

mod bar;
mod bar_slots;
mod buttons;
mod indicator;
mod metrics;
mod overflow;
mod slot;
mod slot_meta;
mod ssh_button;
mod toolbar;
mod toolbar_search;

pub(crate) use bar::paint;
