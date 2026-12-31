// SPDX-License-Identifier: GPL-3.0-or-later

//! Building pane paint metadata for the active split layout.

use std::collections::BTreeMap;

use crate::model::ids::PaneId;
use crate::model::pane::{PaneSpec, PaneStatus};
use crate::model::split::SplitLayout;
use crate::ui::model::PanePaint;

use super::super::state::CorvusApp;

pub(super) fn build_panes(app: &CorvusApp, layout: &SplitLayout) -> BTreeMap<PaneId, PanePaint> {
    let mut panes = BTreeMap::new();
    for slot in &layout.slots {
        let spec = app.workspace.spec(slot.pane);
        let runtime = app.runtimes.get(&slot.pane);
        let status = runtime.map(|rt| rt.status).unwrap_or(PaneStatus::Pending);
        let label = spec.map(PaneSpec::label).unwrap_or_else(|| "shell".into());
        let detail = runtime
            .and_then(|rt| rt.cwd.as_ref())
            .map(|path| path.display().to_string())
            .or_else(|| {
                spec.and_then(|spec| spec.cwd.as_ref())
                    .map(|path| path.display().to_string())
            })
            .or_else(|| runtime.and_then(|rt| rt.terminal_title.clone()))
            .unwrap_or_default();
        panes.insert(
            slot.pane,
            PanePaint {
                status,
                label,
                detail,
                has_surface: runtime.and_then(|rt| rt.surface.as_ref()).is_some(),
            },
        );
    }
    panes
}

pub(super) fn cwd_for(app: &CorvusApp, pane: PaneId) -> Option<String> {
    app.runtimes
        .get(&pane)
        .and_then(|rt| rt.cwd.as_ref())
        .or_else(|| app.workspace.spec(pane).and_then(|spec| spec.cwd.as_ref()))
        .and_then(|path| path.to_str())
        .map(str::to_owned)
}
