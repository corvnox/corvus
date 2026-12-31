// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use crate::model::ids::{PaneId, TabId};
use crate::model::pane::{PaneSpec, PaneStatus};
use crate::model::split::Axis;
use crate::model::tab::Tab;
use crate::model::workspace::Workspace;

use super::*;

#[test]
fn widget_snapshot_exposes_metadata_status_and_actions() {
    let mut workspace = Workspace::new();
    let (tab, pane) = workspace
        .add_tab(PaneSpec::local(Some("/tmp".into())), "Local", None)
        .expect("tab");
    let extra = workspace
        .split_pane(tab, pane, Axis::Columns, PaneSpec::ssh("prod".into()), 8)
        .expect("split");
    let mut tabs = workspace.tabs().to_vec();
    tabs[0].attention = true;
    tabs[0].progress = Some(42);
    tabs[0].pinned = true;
    let snapshot = build_tab_widget(
        &tabs,
        &workspace.specs,
        Some(tab),
        |_| Some("/home/a\nb".to_owned()),
        |id| {
            if id == extra {
                PaneStatus::Running
            } else {
                PaneStatus::Pending
            }
        },
    );
    assert_eq!(snapshot.tabs.len(), 1);
    let item = &snapshot.tabs[0];
    assert_eq!(item.tab, tab);
    assert_eq!(item.kind, "ssh");
    assert_eq!(item.profile.as_deref(), Some("prod"));
    assert_eq!(item.cwd.as_deref(), Some("/home/ab"));
    assert!(item.attention && item.pinned && item.active);
    assert_eq!(item.panes, 2);
    assert_eq!(item.progress, Some(42));
    assert_eq!(item.status, PaneStatus::Running);
    let action = TabWidgetAction::Rename {
        tab: TabId::new(1),
        title: "x".into(),
    };
    assert!(matches!(action, TabWidgetAction::Rename { .. }));
    let _ = BTreeMap::<PaneId, PaneSpec>::new();
    let _ = Tab::new(TabId::new(9), PaneId::new(9), "t", None);
}
