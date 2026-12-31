// SPDX-License-Identifier: GPL-3.0-or-later

//! Localized placeholder title/hint text per pane status.

use crate::i18n::{format, keys, text};
use crate::model::pane::PaneStatus;
use crate::ui::model::{ChromeModel, PanePaint};

pub(super) fn placeholder_text(info: &PanePaint, model: &ChromeModel) -> (String, String) {
    match info.status {
        PaneStatus::Pending => (
            format(
                model.lang,
                keys::layout::PANE_PENDING_TITLE,
                &[("label", &info.label)],
            ),
            text(model.lang, keys::layout::PANE_PENDING_HINT).to_owned(),
        ),
        PaneStatus::Exited(_) => (
            format(
                model.lang,
                keys::layout::PANE_EXITED_TITLE,
                &[("label", &info.label)],
            ),
            text(model.lang, keys::layout::PANE_EXITED_HINT).to_owned(),
        ),
        PaneStatus::Detached => (
            format(
                model.lang,
                keys::layout::PANE_DETACHED_TITLE,
                &[("label", &info.label)],
            ),
            text(model.lang, keys::layout::PANE_DETACHED_HINT).to_owned(),
        ),
        PaneStatus::Running => (info.label.clone(), info.detail.clone()),
    }
}
