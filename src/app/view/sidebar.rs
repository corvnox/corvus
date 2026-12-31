// SPDX-License-Identifier: GPL-3.0-or-later

//! Building sidebar workspace and terminal rows from live state.

mod detail;
mod inline_view;
mod nav;
mod terminal;

use crate::model::sidebar::matches_query;
use crate::ui::model::{SidebarRow, SidebarRowKind, SidebarTerminalRow, SidebarWorkspaceRow};

use super::super::state::CorvusApp;

pub(super) use inline_view::inline_view;

pub(super) fn build_rows(app: &CorvusApp) -> Vec<SidebarRow> {
    let query = app.sidebar.query.clone();
    let filtering = !query.trim().is_empty();
    let mut rows = Vec::new();
    for space in &app.workspace.spaces {
        let workspace_matches = matches_query(&space.title, &query);
        let all: Vec<SidebarTerminalRow> = space
            .tabs
            .iter()
            .map(|tab| terminal::row(app, space, tab))
            .collect();
        let terminals: Vec<SidebarTerminalRow> = if filtering && !workspace_matches {
            all.into_iter()
                .filter(|row| terminal::matches(row, &query))
                .collect()
        } else {
            all
        };
        if filtering && !workspace_matches && terminals.is_empty() {
            continue;
        }
        let expanded = if filtering {
            true
        } else {
            app.sidebar.is_workspace_expanded(space.id)
        };
        let active = app.workspace.active_space == Some(space.id);
        let attention = space.tabs.iter().any(|tab| tab.attention);
        let progress = space.tabs.iter().filter_map(|tab| tab.progress).max();
        rows.push(SidebarRow {
            depth: 0,
            expanded,
            active,
            kind: SidebarRowKind::Workspace(SidebarWorkspaceRow {
                workspace: space.id,
                title: space.title.clone(),
                accent: space.accent.clone(),
                active,
                expanded,
                chevron_phase: app.chevron_phase(space.id, expanded),
                attention,
                progress,
                terminals: space.tabs.len(),
                panes: space.pane_count(),
            }),
        });
        if !expanded {
            continue;
        }
        if space.tabs.is_empty() {
            rows.push(SidebarRow {
                depth: 1,
                expanded: false,
                active: false,
                kind: SidebarRowKind::Empty {
                    workspace: space.id,
                },
            });
            continue;
        }
        for term in terminals {
            let active = term.active;
            rows.push(SidebarRow {
                depth: 1,
                expanded: false,
                active,
                kind: SidebarRowKind::Terminal(term),
            });
        }
    }
    rows
}
