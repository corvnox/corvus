// SPDX-License-Identifier: GPL-3.0-or-later

//! Replacing a workspace's terminal tabs with a validated saved layout.

use std::collections::BTreeMap;

use crate::model::ids::{PaneId, SplitId};
use crate::model::pane::PaneSpec;
use crate::model::split::{PaneNode, PaneTree, SplitNode, clamp_ratio};
use crate::model::tab::Tab;

use super::super::model::Workspace;

impl Workspace {
    /// Replaces a workspace's tabs/specs from decoded layout data, assigning new ids.
    pub fn replace_space_tabs(
        &mut self,
        space_id: crate::model::ids::WorkspaceId,
        tabs: Vec<Tab>,
        specs: &BTreeMap<PaneId, PaneSpec>,
    ) -> Option<Vec<PaneId>> {
        let old: Vec<PaneId> = self
            .space(space_id)?
            .tabs
            .iter()
            .flat_map(Tab::panes)
            .collect();
        for pane in &old {
            self.specs.remove(pane);
        }
        let mut rebuilt = Vec::new();
        let mut new_panes = Vec::new();
        for tab in tabs {
            let tab_id = self.allocate_tab();
            let mut map = BTreeMap::new();
            for old_pane in tab.panes() {
                let new_pane = self.allocate_pane();
                map.insert(old_pane, new_pane);
                if let Some(spec) = specs.get(&old_pane) {
                    self.specs.insert(new_pane, spec.clone());
                }
                new_panes.push(new_pane);
            }
            let (root, next_split) = remap_node(tab.tree.root(), &map);
            let active = map
                .get(&tab.active_pane)
                .copied()
                .or_else(|| map.values().next().copied())?;
            let mut rebuilt_tab = Tab::new(tab_id, active, &tab.title, tab.accent);
            rebuilt_tab.pinned = tab.pinned;
            rebuilt_tab.attention = tab.attention;
            rebuilt_tab.progress = tab.progress;
            rebuilt_tab.zoomed = tab.zoomed;
            rebuilt_tab.tree = PaneTree::from_root(root, next_split);
            rebuilt.push(rebuilt_tab);
        }
        let space = self.space_mut(space_id)?;
        space.tabs = rebuilt;
        space.active_tab = space.tabs.first().map(|tab| tab.id);
        self.active_space = Some(space_id);
        Some(new_panes)
    }
}

fn remap_node(node: &PaneNode, map: &BTreeMap<PaneId, PaneId>) -> (PaneNode, u32) {
    let mut splits = 1u32;
    let root = remap_inner(node, map, &mut splits);
    (root, splits)
}

fn remap_inner(node: &PaneNode, map: &BTreeMap<PaneId, PaneId>, next: &mut u32) -> PaneNode {
    match node {
        PaneNode::Leaf(pane) => {
            let mapped = map.get(pane).copied().unwrap_or(*pane);
            PaneNode::Leaf(mapped)
        }
        PaneNode::Split(split) => {
            let id = *next;
            *next += 1;
            PaneNode::Split(SplitNode {
                id: SplitId::new(id),
                axis: split.axis,
                ratio: clamp_ratio(split.ratio),
                first: Box::new(remap_inner(&split.first, map, next)),
                second: Box::new(remap_inner(&split.second, map, next)),
            })
        }
    }
}
