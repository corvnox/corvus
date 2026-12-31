// SPDX-License-Identifier: GPL-3.0-or-later

//! Builds the tab widget snapshot from workspace and runtime lookups.

use std::collections::BTreeMap;

use crate::model::ids::{PaneId, TabId};
use crate::model::pane::{PaneSpec, PaneStatus};
use crate::model::tab::Tab;

use super::item::{MAX_PROFILE_CHARS, MAX_WIDGET_TABS, TabWidgetItem, TabWidgetSnapshot};

/// Builds a bounded, sanitized tab widget snapshot.
///
/// `cwd_lookup` and `status_lookup` supply runtime pane metadata; the widget
/// itself holds no protocol or PTY logic.
#[must_use]
pub fn build_tab_widget(
    tabs: &[Tab],
    specs: &BTreeMap<PaneId, PaneSpec>,
    active: Option<TabId>,
    cwd_lookup: impl Fn(PaneId) -> Option<String>,
    status_lookup: impl Fn(PaneId) -> PaneStatus,
) -> TabWidgetSnapshot {
    let mut items = Vec::new();
    let mut pane_count = 0usize;
    for (index, tab) in tabs.iter().take(MAX_WIDGET_TABS).enumerate() {
        let pane = tab.active_pane;
        let spec = specs.get(&pane);
        let kind = spec
            .map(|spec| match spec.kind {
                crate::model::pane::SessionKind::Ssh => "ssh",
                crate::model::pane::SessionKind::Local => "local",
            })
            .unwrap_or("local")
            .to_owned();
        let profile = spec
            .and_then(|spec| {
                spec.ssh_profile
                    .clone()
                    .or_else(|| spec.shell_profile.clone())
            })
            .and_then(|name| crate::model::sanitize::sanitize_text(&name, MAX_PROFILE_CHARS));
        let cwd = cwd_lookup(pane).and_then(|raw| TabWidgetItem::clean_tooltip(&raw));
        pane_count += tab.panes().len();
        items.push(TabWidgetItem {
            tab: tab.id,
            index,
            title: tab.title.clone(),
            accent: tab.accent.clone(),
            cwd,
            kind,
            profile,
            status: status_lookup(pane),
            attention: tab.attention,
            progress: tab.progress,
            pinned: tab.pinned,
            active: active == Some(tab.id),
            panes: tab.panes().len(),
        });
    }
    TabWidgetSnapshot {
        tabs: items,
        active,
        pane_count,
    }
}
