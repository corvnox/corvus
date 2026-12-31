// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-section sidebar entry loops, filtering and counts.

mod common;
mod count;
mod folders;
mod paint;
mod profiles;
mod sessions;
mod ssh;

pub(crate) use count::section_count;
pub(crate) use paint::paint_entries;
