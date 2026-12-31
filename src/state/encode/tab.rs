// SPDX-License-Identifier: GPL-3.0-or-later

//! Persisting one terminal tab, its panes and split tree.

use crate::model::ids::PaneId;
use crate::model::pane::{PaneSpec, SessionKind};
use crate::model::tab::Tab;
use crate::model::workspace::Workspace;

use super::super::model::{PersistedKind, PersistedPane, PersistedTab};
use super::node::persist_node;

pub(super) fn persist_tab(workspace: &Workspace, tab: &Tab) -> PersistedTab {
    let panes = tab
        .panes()
        .into_iter()
        .filter_map(|pane| {
            let spec = workspace.spec(pane)?;
            Some(persist_pane(pane, spec))
        })
        .collect();
    PersistedTab {
        id: tab.id.get(),
        title: tab.title.clone(),
        accent: tab.accent.clone(),
        pinned: tab.pinned,
        active_pane: tab.active_pane.get(),
        zoomed: tab.zoomed,
        root: persist_node(tab.tree.root()),
        panes,
    }
}

fn persist_pane(pane: PaneId, spec: &PaneSpec) -> PersistedPane {
    PersistedPane {
        id: pane.get(),
        kind: match spec.kind {
            SessionKind::Local => PersistedKind::Local,
            SessionKind::Ssh => PersistedKind::Ssh,
        },
        cwd: spec
            .cwd
            .as_ref()
            .and_then(|path| path.to_str())
            .map(str::to_owned),
        ssh_profile: spec.ssh_profile.clone(),
        shell_profile: spec.shell_profile.clone(),
        program: spec.program.clone(),
        args: spec.args.clone(),
    }
}
