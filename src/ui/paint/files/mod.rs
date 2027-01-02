// SPDX-License-Identifier: GPL-3.0-or-later

//! Files panel overlay painting: editor-style islands, tree and preview.

mod filter;
mod frame;
mod header;
mod layout;
mod preview;
mod preview_actions;
mod preview_header;
mod preview_lines;
mod tree;
mod tree_row;

pub(crate) use frame::paint;
