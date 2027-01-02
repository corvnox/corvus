// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus theme panel modal painting.

mod actions;
mod ansi;
mod footer;
mod frame;
mod numeric;
mod options;
mod presets;
mod preview;
mod preview_colors;
mod preview_mock;
mod token_row;
mod tokens;

pub(crate) use frame::paint;
