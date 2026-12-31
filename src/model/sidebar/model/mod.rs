// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar state model.

mod folders;
mod query;
mod state;
mod workspaces;

pub use state::{
    DEFAULT_SIDEBAR_WIDTH, MAX_COLLAPSED_WORKSPACES, MAX_FOLDER_ENTRIES, MAX_PATH_BYTES,
    MAX_SIDEBAR_WIDTH, MIN_SIDEBAR_WIDTH, SidebarModel,
};
