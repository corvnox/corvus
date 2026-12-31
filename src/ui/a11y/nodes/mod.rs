// SPDX-License-Identifier: GPL-3.0-or-later

//! Node builders for chrome, sidebar, panes and overlays.

mod chrome;
mod overlay;
mod panes;
mod sidebar;
mod status;
mod tabs;
mod tabs_extra;

pub(super) use chrome::push_chrome;
pub(super) use overlay::push_overlays;
pub(super) use panes::push_panes;
pub(super) use sidebar::push_sidebar;
pub(super) use status::push_status;
