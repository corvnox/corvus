// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-pane text interaction state: selection, search and copy mode.

use std::collections::BTreeMap;
use std::time::Instant;

use crate::model::ids::PaneId;
use window::ui::{SearchState, Selection};
use window::workspace::copy_mode::CopyMode;

/// Text layer state for one pane.
pub struct PaneText {
    /// Mouse drag/committed cell selection.
    pub selection: Selection,
    /// Scrollback search state and overlay visibility.
    pub search: SearchState,
    /// Whether the inline search bar is open for this pane.
    pub search_open: bool,
    /// Keyboard copy-mode state.
    pub copy_mode: CopyMode,
}

impl Default for PaneText {
    fn default() -> Self {
        Self {
            selection: Selection::new(),
            search: SearchState::default(),
            search_open: false,
            copy_mode: CopyMode::default(),
        }
    }
}

/// App-wide text interaction state across panes.
#[derive(Default)]
pub struct TextState {
    /// Per-pane text state (lazily created).
    pub panes: BTreeMap<PaneId, PaneText>,
    /// Pane currently being drag-selected.
    pub selecting: Option<PaneId>,
    /// Scrollbar drag state: pane and grab offset inside the thumb.
    pub scrollbar: Option<(PaneId, f64)>,
    /// Last click for double-click word selection.
    pub last_click: Option<(Instant, PaneId, u16, u16)>,
}
