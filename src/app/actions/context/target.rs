// SPDX-License-Identifier: GPL-3.0-or-later

//! Determining the context menu target under a pointer coordinate.

use crate::model::context::ContextTarget;
use crate::model::sidebar::SidebarItem;

use super::super::super::state::CorvusApp;

pub(super) fn context_target_at(app: &CorvusApp, x: i32, y: i32) -> Option<ContextTarget> {
    for (rect, item) in &app.hit.sidebar_items {
        if !rect.contains(x, y) {
            continue;
        }
        return match item {
            SidebarItem::Workspace(workspace)
            | SidebarItem::WorkspaceToggle(workspace)
            | SidebarItem::WorkspaceNewTerminal(workspace) => Some(ContextTarget::Workspace {
                workspace: *workspace,
            }),
            SidebarItem::Terminal { tab, .. } => Some(ContextTarget::Tab { tab: *tab }),
            SidebarItem::Favorite(index) => {
                let path = app.sidebar.favorites.get(*index)?.clone();
                Some(ContextTarget::Folder {
                    path,
                    favorite_index: Some(*index),
                    recent_index: None,
                })
            }
            SidebarItem::Recent(index) => {
                let path = app.sidebar.recent.get(*index)?.clone();
                let favorite_index = app.sidebar.favorites.iter().position(|fav| fav == &path);
                Some(ContextTarget::Folder {
                    path,
                    favorite_index,
                    recent_index: Some(*index),
                })
            }
            SidebarItem::Ssh(name) => Some(ContextTarget::Ssh { name: name.clone() }),
            SidebarItem::Profile(index) => {
                let name = app.profiles.get(*index)?.name.clone();
                Some(ContextTarget::Profile {
                    index: *index,
                    name,
                })
            }
            SidebarItem::Session(pane) => {
                let tab = app.workspace.tab_of_pane(*pane)?;
                Some(ContextTarget::Session { tab, pane: *pane })
            }
        };
    }
    for hit in &app.hit.workspaces {
        if hit.rect.contains(x, y) {
            return Some(ContextTarget::Workspace {
                workspace: hit.workspace,
            });
        }
    }
    for tab_hit in &app.hit.tabs {
        if tab_hit.rect.contains(x, y) {
            return Some(ContextTarget::Tab { tab: tab_hit.tab });
        }
    }
    for (rect, pane) in &app.hit.panes {
        if rect.contains(x, y) {
            let tab = app.workspace.tab_of_pane(*pane)?;
            return Some(ContextTarget::Session { tab, pane: *pane });
        }
    }
    None
}
