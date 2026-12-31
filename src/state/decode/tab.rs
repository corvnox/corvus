// SPDX-License-Identifier: GPL-3.0-or-later

//! Decoding one persisted terminal tab, its pane specs and split tree.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use crate::model::ids::{PaneId, TabId};
use crate::model::pane::{PaneSpec, SessionKind};
use crate::model::split::PaneTree;
use crate::model::tab::Tab;
use crate::model::workspace::MAX_PANES;

use super::super::error::StateError;
use super::super::model::{PersistedKind, PersistedPane, PersistedTab};

pub(super) fn decode_tab(
    persisted: PersistedTab,
    seen_tabs: &mut BTreeSet<u32>,
    seen_panes: &mut BTreeSet<u32>,
) -> Result<(Tab, BTreeMap<PaneId, PaneSpec>, usize), StateError> {
    if persisted.id == 0 || !seen_tabs.insert(persisted.id) {
        return Err(StateError::Invalid("duplicate or zero tab id".into()));
    }
    if persisted.panes.is_empty() || persisted.panes.len() > MAX_PANES {
        return Err(StateError::Invalid("invalid pane count".into()));
    }
    let mut pane_ids = BTreeSet::new();
    let mut specs = BTreeMap::new();
    for pane in &persisted.panes {
        if pane.id == 0 || !pane_ids.insert(pane.id) || !seen_panes.insert(pane.id) {
            return Err(StateError::Invalid("duplicate or zero pane id".into()));
        }
        specs.insert(PaneId::new(pane.id), decode_spec(pane)?);
    }
    if !pane_ids.contains(&persisted.active_pane) {
        return Err(StateError::Invalid("active pane not found".into()));
    }
    let mut split_ids = BTreeSet::new();
    let mut leaves = BTreeSet::new();
    let root = super::node::decode_node(&persisted.root, 0, &mut split_ids, &mut leaves)?;
    if leaves != pane_ids {
        return Err(StateError::Invalid(
            "split tree leaves mismatch panes".into(),
        ));
    }
    let next_split = split_ids
        .iter()
        .max()
        .copied()
        .unwrap_or(0)
        .saturating_add(1);
    let tree = PaneTree::from_root(root, next_split);
    let mut tab = Tab::new(
        TabId::new(persisted.id),
        PaneId::new(persisted.active_pane),
        &persisted.title,
        persisted.accent,
    );
    tab.pinned = persisted.pinned;
    tab.zoomed = persisted.zoomed;
    tab.tree = tree;
    let count = pane_ids.len();
    Ok((tab, specs, count))
}

fn decode_spec(pane: &PersistedPane) -> Result<PaneSpec, StateError> {
    let cwd = pane.cwd.as_ref().map(PathBuf::from);
    let spec = match pane.kind {
        PersistedKind::Local => PaneSpec {
            kind: SessionKind::Local,
            cwd,
            ssh_profile: pane.ssh_profile.clone(),
            shell_profile: pane.shell_profile.clone(),
            program: pane.program.clone(),
            args: pane.args.clone(),
        },
        PersistedKind::Ssh => PaneSpec {
            kind: SessionKind::Ssh,
            cwd: None,
            ssh_profile: pane.ssh_profile.clone(),
            shell_profile: None,
            program: None,
            args: Vec::new(),
        },
    };
    if !spec.is_valid() {
        return Err(StateError::Invalid("invalid pane spec".into()));
    }
    if let Some(path) = &spec.cwd
        && path
            .to_str()
            .is_none_or(|raw| raw.len() > 4096 || raw.chars().any(char::is_control))
    {
        return Err(StateError::Invalid("invalid pane cwd".into()));
    }
    Ok(spec)
}
