// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the welcome overlay paint view.

use crate::app::state::CorvusApp;
use crate::app::welcome::{cheatsheet, welcome_entries};
use crate::i18n::{keys, text};
use crate::ui::model::{WelcomeRowView, WelcomeView};

pub(super) fn welcome_view(app: &CorvusApp) -> Option<WelcomeView> {
    let state = app.welcome.as_ref()?;
    let lang = app.language;
    let items = welcome_entries(app);
    let selected = state.selected.min(items.len().saturating_sub(1));
    let rows = items
        .into_iter()
        .enumerate()
        .map(|(index, entry)| WelcomeRowView {
            label: entry.title,
            detail: entry.detail,
            selected: index == selected,
        })
        .collect::<Vec<_>>();
    let actions_count = rows.len().min(8);
    let ssh_missing = (app.config.ssh.enabled && app.ssh.helper.is_none())
        .then(|| text(lang, keys::manager::WELCOME_SSH_MISSING).to_owned());
    Some(WelcomeView {
        title: text(lang, keys::manager::WELCOME_TITLE).to_owned(),
        subtitle: text(lang, keys::manager::WELCOME_SUBTITLE).to_owned(),
        actions_title: text(lang, keys::manager::WELCOME_ACTIONS).to_owned(),
        actions_count,
        selected,
        recents_title: text(lang, keys::manager::WELCOME_RECENTS).to_owned(),
        no_recents: text(lang, keys::manager::WELCOME_NO_RECENTS).to_owned(),
        rows,
        cheatsheet_title: text(lang, keys::manager::WELCOME_CHEATSHEET).to_owned(),
        cheatsheet: cheatsheet(app),
        ssh_missing,
        hint: text(lang, keys::manager::WELCOME_HINT).to_owned(),
    })
}
