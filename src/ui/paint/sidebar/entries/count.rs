// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar section entry counts after filtering.

use crate::model::sidebar::{SidebarSection, matches_query};
use crate::ui::model::ChromeModel;

use super::common::path_label;

/// Number of visible entries in a section after filtering.
pub(crate) fn section_count(section: SidebarSection, model: &ChromeModel) -> usize {
    let query = &model.sidebar.model.query;
    match section {
        SidebarSection::Favorites => model
            .sidebar
            .model
            .favorites
            .iter()
            .filter(|path| matches_query(&path_label(path), query))
            .count(),
        SidebarSection::Ssh => {
            if !model.sidebar.ssh_visible {
                return 0;
            }
            model
                .sidebar
                .ssh
                .profiles
                .iter()
                .filter(|p| matches_query(&format!("{} {}", p.label(), p.destination()), query))
                .count()
        }
        SidebarSection::Profiles => model
            .sidebar
            .profiles
            .iter()
            .filter(|p| matches_query(&p.name, query))
            .count(),
        SidebarSection::Recent => model
            .sidebar
            .model
            .recent
            .iter()
            .filter(|path| matches_query(&path_label(path), query))
            .count(),
        SidebarSection::Sessions => model
            .sidebar
            .sessions
            .iter()
            .filter(|session| {
                matches_query(&format!("{} {}", session.label, session.detail), query)
            })
            .count(),
    }
}
