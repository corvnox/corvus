// SPDX-License-Identifier: GPL-3.0-or-later

//! Paint data for selection, search highlights/bar and scrollbars.

use crate::geometry::Rect;
use window::ui::Scrollbar;

/// Inline search bar anchored inside a pane.
pub struct SearchBarView {
    /// Pane inner rectangle to anchor the bar to.
    pub pane: Rect,
    /// Current query text.
    pub query: String,
    /// Localized match/status text.
    pub status: String,
    /// Localized label for the case-sensitive toggle.
    pub case_label: String,
    /// Localized label for the whole-word toggle.
    pub word_label: String,
    /// Whether case sensitivity is enabled.
    pub case_sensitive: bool,
    /// Whether whole-word matching is enabled.
    pub whole_word: bool,
}

/// Scrollbar geometry and drag styling for one pane.
pub struct ScrollbarView {
    /// Computed scrollbar geometry.
    pub geometry: Scrollbar,
    /// Whether the thumb is being dragged.
    pub dragging: bool,
}

/// Text layer paint data built per frame.
#[derive(Default)]
pub struct TextOverlay {
    /// Mouse selection highlight rectangles.
    pub selection: Vec<Rect>,
    /// Inactive search match highlight rectangles.
    pub search_matches: Vec<Rect>,
    /// Active search match highlight rectangles.
    pub search_active: Vec<Rect>,
    /// Copy-mode cursor cell rectangle.
    pub copy_cursor: Option<Rect>,
    /// Pane inner rectangle when copy mode is active.
    pub copy_pane: Option<Rect>,
    /// Inline search bar when open.
    pub search_bar: Option<SearchBarView>,
    /// Pane scrollbars currently shown.
    pub scrollbars: Vec<ScrollbarView>,
}
