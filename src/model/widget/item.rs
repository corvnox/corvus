// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab widget metadata snapshot model.

use crate::model::ids::TabId;
use crate::model::pane::PaneStatus;
use crate::model::sanitize::sanitize_text;

/// Maximum cwd/tooltip characters.
pub const MAX_TOOLTIP_CHARS: usize = 200;
/// Maximum profile label characters.
pub const MAX_PROFILE_CHARS: usize = 64;
/// Maximum snapshot items accepted by hint/window consumers.
pub const MAX_WIDGET_TABS: usize = 64;

/// One tab entry exposed by the Corvnox tab widget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabWidgetItem {
    /// Stable tab id.
    pub tab: TabId,
    /// Strip position.
    pub index: usize,
    /// Sanitized title.
    pub title: String,
    /// Optional `#rrggbb` accent.
    pub accent: Option<String>,
    /// Sanitized active pane cwd (tooltip).
    pub cwd: Option<String>,
    /// `local` or `ssh` kind label.
    pub kind: String,
    /// Active profile/SSH name when present.
    pub profile: Option<String>,
    /// Active pane status.
    pub status: PaneStatus,
    /// Attention flag (bell/notification).
    pub attention: bool,
    /// Optional 0..=100 progress.
    pub progress: Option<u8>,
    /// Pinned state.
    pub pinned: bool,
    /// Whether this tab is active.
    pub active: bool,
    /// Number of panes in the tab.
    pub panes: usize,
}

impl TabWidgetItem {
    /// Sanitizes metadata text fields when constructing widget items.
    #[must_use]
    pub fn clean_tooltip(raw: &str) -> Option<String> {
        sanitize_text(raw, MAX_TOOLTIP_CHARS)
    }
}

/// Immutable snapshot consumed by the Corvus tab bar and external queries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TabWidgetSnapshot {
    /// Tabs in strip order.
    pub tabs: Vec<TabWidgetItem>,
    /// Active tab id when any.
    pub active: Option<TabId>,
    /// Total panes across tabs.
    pub pane_count: usize,
}
