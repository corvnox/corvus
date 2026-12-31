// SPDX-License-Identifier: GPL-3.0-or-later

//! Individual tab slot painting: accent, icon, title, progress and close button.

pub(crate) mod badges;
mod close;
mod slot;
mod slot_frame;
mod slot_meta;

pub(crate) use close::paint_close;
pub(crate) use slot::paint_tab;
