// SPDX-License-Identifier: GPL-3.0-or-later

//! Computing the hovered control tooltip after the short show delay.

use std::time::Duration;

use crate::app::state::CorvusApp;
use crate::i18n::text;
use crate::model::sanitize::sanitize_text;
use crate::ui::model::TooltipView;

use super::tooltip_targets::{button_target, sidebar_target};

const TOOLTIP_DELAY: Duration = Duration::from_millis(300);

pub(super) fn tooltip_view(app: &CorvusApp) -> Option<TooltipView> {
    if app.motion_reduced() || app.anim.hover_started.elapsed() < TOOLTIP_DELAY {
        return None;
    }
    let overlays = app.modal.is_some()
        || app.palette.is_some()
        || app.context.is_some()
        || app.files.is_some()
        || app.settings.is_some();
    if overlays && !app.smoke {
        return None;
    }
    let lang = app.language;
    let (raw, anchor) = if let Some(button) = app.hover.button {
        let (key, rect) = button_target(app, button)?;
        (text(lang, key).to_owned(), rect)
    } else if let Some(workspace) = app.hover.workspace {
        let title = app.workspace.space(workspace)?.title.clone();
        let rect = app
            .hit
            .workspaces
            .iter()
            .find(|hit| hit.workspace == workspace)?
            .rect;
        (title, rect)
    } else if let Some(tab) = app.hover.tab {
        let title = app.workspace.tab(tab)?.title.clone();
        let rect = app.hit.tabs.iter().find(|hit| hit.tab == tab)?.rect;
        (title, rect)
    } else if let Some(item) = &app.hover_sidebar {
        let (raw, rect) = sidebar_target(app, item)?;
        (raw, rect)
    } else {
        return None;
    };
    let clean = sanitize_text(&raw, 120).unwrap_or_default();
    if clean.is_empty() {
        return None;
    }
    Some(TooltipView {
        text: clean,
        anchor,
    })
}
