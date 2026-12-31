// SPDX-License-Identifier: GPL-3.0-or-later

//! Active tab split area and pane paint metadata.

use std::collections::BTreeMap;

use crate::model::ids::{PaneId, TabId};
use crate::model::pane::PaneStatus;
use crate::model::split::SplitLayout;

/// Active tab split area and pane metadata.
pub struct SplitView {
    /// Active tab id.
    pub tab: Option<TabId>,
    /// Computed layout (zoomed layouts contain only the active slot).
    pub layout: SplitLayout,
    /// Focused pane.
    pub active_pane: Option<PaneId>,
    /// Whether the focused pane is zoomed.
    pub zoomed: bool,
    /// Per-pane paint metadata.
    pub panes: BTreeMap<PaneId, PanePaint>,
}

/// Paint metadata for one pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanePaint {
    /// Current pane status.
    pub status: PaneStatus,
    /// Label (`local`/`ssh:name`).
    pub label: String,
    /// Sanitized cwd or title detail.
    pub detail: String,
    /// Whether a rendered surface is available.
    pub has_surface: bool,
}
