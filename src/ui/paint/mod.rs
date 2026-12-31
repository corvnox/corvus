// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus chrome painting: sidebar, tabs, panes, overlays and hit regions.

mod context;
mod controls;
mod frame;
mod modal;
mod palette_panel;
mod palette_rows;
mod panes;
mod sidebar;
mod status;
mod tab_parts;
mod tabs;

pub use frame::{Painted, paint};
