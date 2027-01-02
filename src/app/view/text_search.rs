// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the inline search overlay bar and highlights.

use crate::app::state::CorvusApp;
use crate::app::text::PaneText;
use crate::geometry::Rect;
use crate::i18n::{format, keys, text};
use crate::model::ids::PaneId;
use crate::ui::model::{SearchBarView, TextOverlay};

use super::text::collect_span;

pub(super) fn bind_search(
    app: &CorvusApp,
    pane: PaneId,
    inner: Rect,
    state: &PaneText,
    overlay: &mut TextOverlay,
) {
    if let Some(runtime) = app.runtimes.get(&pane) {
        for highlight in runtime.search_highlights(&state.search) {
            if let Some((start, end)) = highlight.selection.normalized() {
                let target = if highlight.active {
                    &mut overlay.search_active
                } else {
                    &mut overlay.search_matches
                };
                collect_span(app, pane, start, end, target);
            }
        }
    }
    overlay.search_bar = Some(SearchBarView {
        pane: inner,
        query: state.search.query().to_owned(),
        status: search_status(app, state),
        case_label: text(app.language, keys::text::SEARCH_CASE).to_owned(),
        word_label: text(app.language, keys::text::SEARCH_WORD).to_owned(),
        case_sensitive: state.search.options().case_sensitive,
        whole_word: state.search.options().whole_word,
    });
}

fn search_status(app: &CorvusApp, state: &PaneText) -> String {
    if state.search.query().is_empty() {
        return String::new();
    }
    match state.search.counts() {
        Some((0, 0)) => text(app.language, keys::text::SEARCH_NO_MATCHES).to_owned(),
        Some((current, total)) => format(
            app.language,
            keys::text::SEARCH_STATUS,
            &[
                ("current", &current.to_string()),
                ("total", &total.to_string()),
            ],
        ),
        None => text(app.language, keys::text::SEARCH_PROMPT).to_owned(),
    }
}
