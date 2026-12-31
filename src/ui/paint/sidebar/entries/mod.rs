// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-section sidebar entry loops, filtering and counts.

mod common;
mod count;
mod empty_row;
mod folders;
mod markers;
mod paint;
mod profiles;
mod row_base;
mod ssh;
mod status;
mod terminal_row;
mod terminal_text;
mod workspace_meta;
mod workspace_row;
mod workspace_title;
mod workspaces;

pub(crate) use count::section_count;
pub(crate) use paint::paint_entries;
