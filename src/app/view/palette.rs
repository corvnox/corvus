// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the localized palette/quick-open paint view.

use crate::i18n::{keys, text};
use crate::ui::model::{PaletteItem, PaletteView};

use super::super::palette::PaletteKind;
use super::super::state::CorvusApp;

pub(super) fn palette_view(app: &CorvusApp) -> Option<PaletteView> {
    let state = app.palette.as_ref()?;
    let results = app.palette_results();
    let items = results
        .iter()
        .map(|entry| PaletteItem {
            title: entry.title.clone(),
            description: entry.description.clone(),
            shortcut: entry.shortcut.clone(),
            highlight: entry.highlight.clone(),
            enabled: entry.enabled,
        })
        .collect();
    let placeholder_key = match state.kind {
        PaletteKind::Commands => keys::context::PALETTE_PLACEHOLDER,
        PaletteKind::QuickOpen => keys::palette::PALETTE_QUICK_PLACEHOLDER,
        PaletteKind::Launcher => keys::files::LAUNCHER_PLACEHOLDER,
    };
    Some(PaletteView {
        query: state.query.clone(),
        placeholder: text(app.language, placeholder_key).to_owned(),
        no_results: text(app.language, keys::context::PALETTE_NO_RESULTS).to_owned(),
        items,
        selected: state.selected.min(results.len().saturating_sub(1)),
    })
}
