// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the visual layout manager paint view.

use crate::app::layouts::layout_preview;
use crate::app::state::CorvusApp;
use crate::i18n::{keys, text};
use crate::model::ids::WorkspaceId;
use crate::ui::model::{LayoutsRowView, LayoutsView};

pub(super) fn layouts_view(app: &CorvusApp) -> Option<LayoutsView> {
    let state = app.layouts_panel.as_ref()?;
    let lang = app.language;
    let selected = state.selected.min(app.layouts.len().saturating_sub(1));
    let rows = app
        .layouts
        .iter()
        .enumerate()
        .map(|(index, layout)| {
            let workspace = layout
                .workspace
                .and_then(|id| app.workspace.space(WorkspaceId::new(id)))
                .map(|space| space.title.clone())
                .unwrap_or_default();
            let preview = layout_preview(lang, layout);
            let detail = if workspace.is_empty() {
                preview
            } else {
                format!("{workspace} · {preview}")
            };
            let key = layout
                .workspace
                .map(|id| format!("{id}:{}", layout.name))
                .unwrap_or_default();
            LayoutsRowView {
                title: layout.name.clone(),
                detail,
                preview: String::new(),
                default: app.default_layout.as_deref() == Some(key.as_str()),
                selected: index == selected,
            }
        })
        .collect();
    let editing = state.edit.as_ref().map(|(_, buffer)| buffer.clone());
    let hint_key = if editing.is_some() {
        keys::manager::LAYOUTS_EDIT_HINT
    } else {
        keys::manager::LAYOUTS_HINT
    };
    Some(LayoutsView {
        title: text(lang, keys::manager::LAYOUTS_MANAGER_TITLE).to_owned(),
        rows,
        selected,
        empty: text(lang, keys::manager::LAYOUTS_MANAGER_EMPTY).to_owned(),
        editing,
        edit_label: text(lang, keys::layout::LAYOUTS_NAME).to_owned(),
        hint: text(lang, hint_key).to_owned(),
    })
}
