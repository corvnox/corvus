// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse press routing: overlays, chrome controls, sidebar, dividers and panes.

mod chrome;
mod click;
mod overlay;
mod terminal;

pub use click::on_mouse_press;
pub(super) use terminal::pane_inner_rect;
