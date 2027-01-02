// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the files panel paint view from files panel state.

use crate::app::state::CorvusApp;
use crate::i18n::{keys, text};
use crate::ui::model::{FilesRowView, FilesView};

use super::super::files::FilesMode;
use super::files_preview_view;

pub(super) fn files_view(app: &CorvusApp) -> Option<FilesView> {
    let panel = app.files.as_ref()?;
    let rows = panel.tree.rows(&panel.filter);
    let selected = panel.selected.min(rows.len().saturating_sub(1));
    let rows_view = rows
        .iter()
        .enumerate()
        .map(|(index, row)| FilesRowView {
            name: row.entry.name.clone(),
            depth: row.depth,
            is_dir: row.entry.is_dir,
            expanded: panel.tree.is_expanded(&row.entry.path),
            selected: index == selected,
        })
        .collect();
    let mode_label = match panel.mode {
        FilesMode::Browse => None,
        FilesMode::PickFolder => {
            Some(text(app.language, keys::files::FILES_MODE_PICK_FOLDER).to_owned())
        }
        FilesMode::PickFile => {
            Some(text(app.language, keys::files::FILES_MODE_PICK_FILE).to_owned())
        }
    };
    let preview = files_preview_view::build(app, panel);
    let can_actions = preview.is_some() || rows.get(selected).is_some_and(|row| !row.entry.is_dir);
    Some(FilesView {
        title: text(app.language, keys::files::FILES_TITLE).to_owned(),
        root: panel.tree.root().display().to_string(),
        filter: panel.filter.clone(),
        filter_placeholder: text(app.language, keys::files::FILES_FILTER).to_owned(),
        mode_label,
        rows: rows_view,
        selected,
        empty: text(app.language, keys::files::FILES_EMPTY).to_owned(),
        no_preview: text(app.language, keys::files::FILES_NO_PREVIEW).to_owned(),
        preview,
        open_label: text(app.language, keys::files::FILES_OPEN_SYSTEM).to_owned(),
        insert_label: text(app.language, keys::files::FILES_INSERT_PATH).to_owned(),
        hint: text(app.language, keys::files::FILES_HINT).to_owned(),
        can_actions,
    })
}
