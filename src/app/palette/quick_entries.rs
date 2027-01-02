// SPDX-License-Identifier: GPL-3.0-or-later

//! Assembling all quick-open palette sections in display order.

use crate::app::state::CorvusApp;

use super::command_entries::command_entries;
use super::entries::PaletteEntry;
use super::quick_files::workspace_files;
use super::quick_places::{folders, layouts, profiles};
use super::quick_sections::{ssh_profiles, tabs, workspaces};

pub(super) fn quick_entries(app: &CorvusApp) -> Vec<PaletteEntry> {
    let mut items = Vec::new();
    items.extend(workspaces(app));
    items.extend(tabs(app));
    items.extend(ssh_profiles(app));
    items.extend(profiles(app));
    items.extend(folders(app));
    items.extend(layouts(app));
    items.extend(workspace_files(app));
    items.extend(command_entries(app));
    items
}
