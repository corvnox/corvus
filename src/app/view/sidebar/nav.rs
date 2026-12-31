// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard navigation items derived from sidebar tree rows.

use crate::model::sidebar::SidebarItem;
use crate::ui::model::SidebarRowKind;

use super::super::super::state::CorvusApp;
use super::build_rows;

impl CorvusApp {
    /// Navigable workspace-tree items in painted order for keyboard routing.
    #[must_use]
    pub(crate) fn sidebar_nav_items(&self) -> Vec<SidebarItem> {
        build_rows(self)
            .into_iter()
            .map(|row| match row.kind {
                SidebarRowKind::Workspace(row) => SidebarItem::Workspace(row.workspace),
                SidebarRowKind::Terminal(row) => SidebarItem::Terminal {
                    workspace: row.workspace,
                    tab: row.tab,
                },
                SidebarRowKind::Empty { workspace } => SidebarItem::WorkspaceNewTerminal(workspace),
            })
            .collect()
    }
}
