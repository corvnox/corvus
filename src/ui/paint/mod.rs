// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus chrome painting: sidebar, tabs, panes, overlays and hit regions.

mod context;
mod context_row;
mod controls;
mod drag;
mod drag_ghost;
mod drag_shape;
mod fade;
mod frame;
mod modal;
mod notice;
mod palette_panel;
mod palette_row;
mod palette_rows;
mod panes;
mod sidebar;
mod status;
mod surface;
mod tab_parts;
mod tabs;
mod workspaces;

pub use frame::{Painted, paint};
