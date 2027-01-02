// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus chrome painting: sidebar, tabs, panes, overlays and hit regions.

mod context;
mod context_row;
mod controls;
mod detached;
mod detached_rows;
mod drag;
mod drag_ghost;
mod drag_shape;
mod fade;
mod files;
mod focus;
mod frame;
mod layouts;
mod layouts_row;
mod layouts_rows;
mod modal;
mod notice;
mod palette_layout;
mod palette_panel;
mod palette_row;
mod palette_rows;
mod panes;
mod settings;
mod sidebar;
mod status;
mod surface;
mod tab_parts;
mod tabs;
mod text;
mod text_copy_mode;
mod text_search;
mod tooltip;
mod welcome;
mod welcome_left;
mod welcome_right;
mod welcome_row;
mod workspaces;

pub use frame::{Painted, paint};
