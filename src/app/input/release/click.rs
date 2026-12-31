// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome drag/drop completion and deferred click activation on release.

use std::time::{Duration, Instant};

use crate::app::drag::PendingClick;
use crate::model::sidebar::SidebarItem;

use super::super::super::state::CorvusApp;
use super::super::press::activate_item;

pub(super) fn finish(app: &mut CorvusApp) -> bool {
    let drag = app.chrome_drag.take();
    let pending = app.pending_click.take();
    let Some(drag) = drag else {
        if let Some(click) = pending {
            activate_click(app, click);
            app.dirty = true;
            return true;
        }
        return false;
    };
    if drag.active {
        if let Some(target) = drag.target {
            crate::app::drag::apply_drop(app, &drag.source, target);
        }
        app.dirty = true;
        return true;
    }
    if let Some(click) = pending {
        activate_click(app, click);
        app.dirty = true;
        return true;
    }
    false
}

fn activate_click(app: &mut CorvusApp, click: PendingClick) {
    match click {
        PendingClick::Workspace(id) => app.focus_workspace(id),
        PendingClick::Tab(tab) => app.focus_tab(tab),
        PendingClick::Sidebar(item) => activate_sidebar(app, item),
    }
}

fn activate_sidebar(app: &mut CorvusApp, item: SidebarItem) {
    let now = Instant::now();
    let renameable = matches!(
        item,
        SidebarItem::Workspace(_) | SidebarItem::Terminal { .. }
    );
    let double = renameable
        && app
            .last_sidebar_click
            .as_ref()
            .is_some_and(|(at, previous)| {
                previous == &item && now.duration_since(*at) <= Duration::from_millis(400)
            });
    app.last_sidebar_click = Some((now, item.clone()));
    if double {
        app.start_inline_rename(&item);
    } else {
        activate_item(app, item);
    }
}
