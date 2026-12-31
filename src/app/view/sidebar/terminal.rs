// SPDX-License-Identifier: GPL-3.0-or-later

//! Building one terminal tab row for the sidebar tree.

use crate::model::pane::{PaneSpec, PaneStatus, SessionKind};
use crate::model::sidebar::matches_query;
use crate::model::tab::Tab;
use crate::model::workspace::Space;
use crate::ui::model::SidebarTerminalRow;

use super::super::super::state::CorvusApp;
use super::detail::short_path;

pub(super) fn row(app: &CorvusApp, space: &Space, tab: &Tab) -> SidebarTerminalRow {
    let pane = tab.active_pane;
    let spec = app.workspace.spec(pane);
    let kind = match spec.map(|spec| spec.kind) {
        Some(SessionKind::Ssh) => "ssh",
        _ => "local",
    };
    let detail = spec
        .and_then(|spec| {
            spec.ssh_profile
                .clone()
                .or_else(|| spec.shell_profile.clone())
        })
        .and_then(|name| crate::model::sanitize::sanitize_text(&name, 48))
        .or_else(|| {
            let cwd = app
                .runtimes
                .get(&pane)
                .and_then(|runtime| runtime.cwd.clone())
                .or_else(|| spec.and_then(|spec| spec.cwd.clone()));
            cwd.as_deref().map(short_path)
        })
        .unwrap_or_else(|| PaneSpec::label(spec.unwrap_or(&PaneSpec::local(None))));
    let status = app
        .runtimes
        .get(&pane)
        .map(|runtime| runtime.status)
        .unwrap_or(PaneStatus::Pending);
    SidebarTerminalRow {
        workspace: space.id,
        tab: tab.id,
        title: tab.title.clone(),
        accent: tab.accent.clone(),
        kind: kind.to_owned(),
        detail,
        status,
        attention: tab.attention,
        progress: tab.progress,
        pinned: tab.pinned,
        active: app.workspace.active_space == Some(space.id) && space.active_tab == Some(tab.id),
        panes: tab.panes().len(),
    }
}

pub(super) fn matches(row: &SidebarTerminalRow, query: &str) -> bool {
    let haystack = format!(
        "{} {} {} {} {}",
        row.title,
        row.kind,
        row.detail,
        row.status.label(),
        if row.pinned { "pinned" } else { "" }
    );
    matches_query(&haystack, query)
}
