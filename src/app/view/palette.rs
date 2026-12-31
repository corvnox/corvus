// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the command palette paint view.

use crate::ui::model::PaletteView;

use super::super::state::CorvusApp;

pub(super) fn palette_view(app: &CorvusApp) -> Option<PaletteView> {
    let state = app.palette.as_ref()?;
    let matches = state.matches();
    Some(PaletteView {
        query: state.query.clone(),
        items: matches
            .iter()
            .map(|command| (command.title.to_owned(), command.shortcut.to_owned()))
            .collect(),
        selected: state.selected.min(matches.len().saturating_sub(1)),
    })
}
