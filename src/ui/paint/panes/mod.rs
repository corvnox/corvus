// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane border, divider and placeholder painting.

mod borders;
mod divider;
mod frame;
mod island_divider;
mod pane_frame;
mod placeholder;
mod placeholder_text;

pub(crate) use frame::paint;
