// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar sections, items, filtering and state model.

mod filter;
mod item;
mod model;
mod section;

pub use filter::{MAX_QUERY_CHARS, matches_query, sanitize_query};
pub use item::SidebarItem;
pub use model::{MAX_FOLDER_ENTRIES, MAX_PATH_BYTES, SidebarModel};
pub use section::SidebarSection;

#[cfg(test)]
mod tests;
