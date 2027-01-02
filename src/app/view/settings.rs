// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the settings panel paint view from settings state.

use crate::app::settings::{
    SettingRow, SettingsTab, filtered_general, filtered_keys, row_value, shortcut_label,
};
use crate::app::state::CorvusApp;
use crate::i18n::{keys, text};
use crate::ui::model::{SettingsRowView, SettingsView};

pub(super) fn settings_view(app: &CorvusApp) -> Option<SettingsView> {
    let state = app.settings.as_ref()?;
    let lang = app.language;
    let mut rows = Vec::new();
    match state.tab {
        SettingsTab::General => {
            let list = filtered_general(lang, &state.filter);
            let selected = state.selected.min(list.len().saturating_sub(1));
            for (index, row) in list.into_iter().enumerate() {
                let value = if row == SettingRow::FontFamily && state.editing.is_some() {
                    format!("{}|", state.editing.clone().unwrap_or_default())
                } else {
                    row_value(lang, row, &state.working)
                };
                rows.push(SettingsRowView {
                    section: Some(text(lang, row.section_key()).to_owned()),
                    label: row.label(lang).to_owned(),
                    value,
                    selected: index == selected,
                });
            }
        }
        SettingsTab::Keys => {
            let list = filtered_keys(lang, &state.filter, &state.working.shortcuts);
            let selected = state.selected.min(list.len().saturating_sub(1));
            for (position, index) in list.into_iter().enumerate() {
                let raw = state.working.shortcuts.entry(index).unwrap_or("");
                let value = if state.capture == Some(index) {
                    text(lang, keys::settings::SETTINGS_PRESS_KEYS).to_owned()
                } else if raw.is_empty() {
                    text(lang, keys::settings::SETTINGS_UNBOUND).to_owned()
                } else {
                    raw.to_owned()
                };
                rows.push(SettingsRowView {
                    section: None,
                    label: shortcut_label(lang, index).to_owned(),
                    value,
                    selected: position == selected,
                });
            }
        }
    }
    let hint_key = match state.tab {
        SettingsTab::General => keys::settings::SETTINGS_HINT,
        SettingsTab::Keys => keys::settings::SETTINGS_KEYS_HINT,
    };
    Some(SettingsView {
        title: text(lang, keys::settings::SETTINGS_TITLE).to_owned(),
        tab_general: text(lang, keys::settings::SETTINGS_TAB_GENERAL).to_owned(),
        tab_keys: text(lang, keys::settings::SETTINGS_TAB_KEYS).to_owned(),
        general_active: state.tab == SettingsTab::General,
        keys_active: state.tab == SettingsTab::Keys,
        filter: state.filter.clone(),
        filter_placeholder: text(lang, keys::settings::SETTINGS_SEARCH).to_owned(),
        search_focused: state.search_focused,
        selected: state.selected,
        error: state.error.clone(),
        hint: text(lang, hint_key).to_owned(),
        save_label: text(lang, keys::settings::SETTINGS_SAVE).to_owned(),
        revert_label: text(lang, keys::settings::SETTINGS_REVERT).to_owned(),
        reset_label: text(lang, keys::settings::SETTINGS_RESET).to_owned(),
        rows,
    })
}
