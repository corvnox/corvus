// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane border, divider and placeholder painting.

mod borders;
mod divider;
mod frame;
mod placeholder;

pub(crate) use frame::paint;
