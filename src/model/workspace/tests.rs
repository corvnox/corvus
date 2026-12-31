// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace hierarchy behavior tests.

use crate::model::pane::PaneSpec;
use crate::model::split::Axis;

use super::Workspace;

#[test]
fn workspaces_hold_independent_terminal_tabs_and_splits() {
    let mut workspace = Workspace::new();
    let first = workspace.add_space("Work", None).expect("workspace");
    let (tab_a, pane_a) = workspace
        .add_tab(PaneSpec::local(Some("/tmp".into())), "A", None)
        .expect("tab a");
    workspace
        .split_pane(tab_a, pane_a, Axis::Columns, PaneSpec::local(None), 8)
        .expect("split");
    let second = workspace.add_space("Ops", None).expect("workspace 2");
    let (tab_b, _) = workspace
        .add_tab(PaneSpec::ssh("prod".into()), "B", None)
        .expect("tab b");
    assert_eq!(workspace.spaces.len(), 2);
    assert_eq!(workspace.tabs().len(), 1);
    assert_eq!(workspace.tabs()[0].id, tab_b);
    assert_eq!(workspace.tab_count(), 2);
    assert_eq!(workspace.pane_count(), 3);
    assert_eq!(workspace.space_of_tab(tab_b), Some(second));
    assert_eq!(workspace.space_of_tab(tab_a), Some(first));
    assert!(workspace.focus_space(first));
    assert_eq!(workspace.active_space, Some(first));
    assert_eq!(workspace.tab_index(tab_a), Some(0));
}

#[test]
fn closing_last_tab_keeps_empty_workspace_and_cycles_spaces() {
    let mut workspace = Workspace::new();
    let first = workspace.add_space("One", None).expect("one");
    let (tab, _) = workspace
        .add_tab(PaneSpec::local(None), "T", None)
        .expect("tab");
    let second = workspace.add_space("Two", None).expect("two");
    workspace
        .add_tab(PaneSpec::local(None), "U", None)
        .expect("tab u");
    workspace.focus_space(second);
    workspace.cycle_space(false);
    assert_eq!(workspace.active_space, Some(first));
    workspace.focus_tab(tab);
    assert!(workspace.remove_tab(tab));
    assert_eq!(workspace.spaces.len(), 2);
    assert_eq!(workspace.active_space, Some(first));
    assert!(
        workspace
            .space(first)
            .is_some_and(|space| space.tabs.is_empty())
    );
    assert!(workspace.remove_space(first));
    assert_eq!(workspace.spaces.len(), 1);
    assert_eq!(workspace.active_space, Some(second));
    assert!(workspace.rename_space(second, "Renamed"));
    assert_eq!(
        workspace.space(second).map(|s| s.title.as_str()),
        Some("Renamed")
    );
}
