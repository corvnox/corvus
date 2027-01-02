// SPDX-License-Identifier: GPL-3.0-or-later

//! Selection extraction, search and scrollback geometry for terminal text.

use corvnox_types::CellPos;
use window::ui::{
    ScreenSource, SearchDirection, SearchHighlight, SearchState, Selection, SelectionSource,
};

use super::model::PaneRuntime;

impl PaneRuntime {
    fn screen_ref(&self) -> Option<&corvnox_kernel::Screen> {
        self.session
            .as_ref()
            .map(|session| session.pane().terminal().screen())
    }

    /// Extracts selected text from the visible viewport including scrollback.
    #[must_use]
    pub fn selection_text(&self, selection: &Selection) -> Option<String> {
        let screen = self.screen_ref()?;
        let source = ScreenSource::with_offset(screen, self.scroll_offset);
        selection.text(&source)
    }

    /// Returns `(scrollback_len, rows)` for the live screen.
    #[must_use]
    pub fn scrollback_metrics(&self) -> Option<(usize, usize)> {
        let screen = self.screen_ref()?;
        Some((screen.scrollback_len(), screen.size().rows))
    }

    /// Word (or single cell) column bounds around `(row, col)` for double-click.
    #[must_use]
    pub fn word_bounds(&self, row: u16, col: u16) -> Option<(u16, u16)> {
        let screen = self.screen_ref()?;
        let source = ScreenSource::with_offset(screen, self.scroll_offset);
        let size = source.size();
        if usize::from(row) >= size.rows || usize::from(col) >= size.cols {
            return None;
        }
        let is_word = |c: u16| -> bool {
            source
                .cell_text(CellPos::new(usize::from(row), usize::from(c)))
                .is_some_and(|text| {
                    text.chars()
                        .any(|ch| ch.is_alphanumeric() || ch == '_' || ch == '-')
                })
        };
        if !is_word(col) {
            return Some((col, col));
        }
        let mut start = col;
        while start > 0 && is_word(start - 1) {
            start -= 1;
        }
        let mut end = col;
        let max_col = (size.cols.saturating_sub(1)) as u16;
        while end < max_col && is_word(end + 1) {
            end += 1;
        }
        Some((start, end))
    }

    /// Visible highlights for `search` at the current viewport offset.
    #[must_use]
    pub fn search_highlights(&self, search: &SearchState) -> Vec<SearchHighlight> {
        match self.screen_ref() {
            Some(screen) => search.highlights(screen, self.scroll_offset),
            None => Vec::new(),
        }
    }

    /// Navigates `search` in `direction`, scrolling to the match when found.
    pub fn search_navigate(
        &mut self,
        search: &mut SearchState,
        direction: SearchDirection,
    ) -> bool {
        let Some(screen) = self.screen_ref() else {
            search.invalidate();
            return false;
        };
        let located = search.navigate(screen, direction);
        let max = screen.scrollback_len();
        self.surface_dirty = true;
        match located {
            Some(offset) => {
                self.scroll_offset = offset.min(max);
                true
            }
            None => false,
        }
    }
}
