// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar panel painting: search, section headers and rows.

mod chevron;
mod entries;
mod frame;
mod frame_metrics;
mod header_actions;
mod header_icons;
mod headers;
mod hint;
mod row_icon;
mod row_surface;
mod rows;
mod search;

pub(crate) use frame::paint;
