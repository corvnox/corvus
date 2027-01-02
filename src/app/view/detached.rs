// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the detached sessions panel paint view.

use crate::app::state::CorvusApp;
use crate::i18n::{keys, text};
use crate::ui::model::{DetachedRowView, DetachedView};

pub(super) fn detached_view(app: &CorvusApp) -> Option<DetachedView> {
    let state = app.detached.as_ref()?;
    let lang = app.language;
    let selected = state.selected.min(state.sessions.len().saturating_sub(1));
    let rows = state
        .sessions
        .iter()
        .enumerate()
        .map(|(index, info)| DetachedRowView {
            label: format!("#{} · {}x{}", info.id, info.cols, info.rows),
            detail: format!(
                "{} · {} {}",
                info.id,
                text(
                    lang,
                    if info.alive {
                        keys::manager::DETACHED_ALIVE
                    } else {
                        keys::manager::DETACHED_EXITED
                    }
                ),
                info.buffered
            ),
            selected: index == selected,
        })
        .collect();
    Some(DetachedView {
        title: text(lang, keys::manager::DETACHED_TITLE).to_owned(),
        rows,
        selected,
        empty: text(lang, keys::manager::DETACHED_EMPTY).to_owned(),
        hint: text(lang, keys::manager::DETACHED_HINT).to_owned(),
    })
}
