// SPDX-License-Identifier: GPL-3.0-or-later

//! Motion animation clocks and cached notice tracking.

use std::collections::BTreeMap;
use std::time::Instant;

use crate::model::ids::WorkspaceId;
use crate::model::sidebar::SidebarItem;

/// Focus state saved while a modal/palette overlay is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusSnapshot {
    pub search_focused: bool,
    pub sidebar_focused: bool,
    pub sidebar_focus: Option<SidebarItem>,
}

/// Tracks animation start instants and last-seen notice text.
pub struct AnimState {
    pub overlay_started: Option<Instant>,
    pub hover_started: Instant,
    pub notice_started: Option<Instant>,
    pub notice_cached: String,
    pub drag_started: Option<Instant>,
    pub previous_overlay: bool,
    pub chevrons: BTreeMap<WorkspaceId, (Instant, bool, bool)>,
    pub notice_history: Vec<String>,
    pub focus_snapshot: Option<FocusSnapshot>,
}

impl AnimState {
    /// Creates motion state anchored at `now`.
    #[must_use]
    pub fn new(now: Instant) -> Self {
        Self {
            overlay_started: None,
            hover_started: now,
            notice_started: None,
            notice_cached: String::new(),
            drag_started: None,
            previous_overlay: false,
            chevrons: BTreeMap::new(),
            notice_history: Vec::new(),
            focus_snapshot: None,
        }
    }
}
