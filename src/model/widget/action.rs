// SPDX-License-Identifier: GPL-3.0-or-later

//! Actions that the Corvus tab widget can dispatch to Corvnox.

use crate::model::ids::TabId;

/// Action emitted by the Corvnox-controlled tab widget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TabWidgetAction {
    /// Focus a tab.
    Select(TabId),
    /// Close a tab.
    Close(TabId),
    /// Rename a tab with sanitized text.
    Rename {
        /// Target tab.
        tab: TabId,
        /// Proposed new title.
        title: String,
    },
    /// Pin or unpin a tab.
    Pin {
        /// Target tab.
        tab: TabId,
        /// Desired pinned state.
        pinned: bool,
    },
    /// Move a tab to a strip index.
    Move {
        /// Target tab.
        tab: TabId,
        /// Destination index in the strip.
        index: usize,
    },
    /// Detach a tab into a saved/daemon session.
    Detach(TabId),
    /// Focus the next pane inside a tab.
    NextPane(TabId),
    /// Focus the previous pane inside a tab.
    PreviousPane(TabId),
    /// Close a specific pane inside a tab.
    ClosePane {
        /// Owning tab.
        tab: TabId,
        /// Pane to close.
        pane: crate::model::ids::PaneId,
    },
}
