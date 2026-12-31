// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar focused item activation, rename prompts and close confirmations.

use crate::app::modal::{ConfirmAction, confirm_modal};
use crate::app::state::CorvusApp;
use crate::i18n::keys;
use crate::model::sidebar::SidebarItem;

pub(super) fn activate_focused(app: &mut CorvusApp) {
    let Some(focus) = app.sidebar.focus.clone() else {
        return;
    };
    match focus {
        SidebarItem::Workspace(workspace) => app.focus_workspace(workspace),
        SidebarItem::WorkspaceNewTerminal(workspace) => app.new_terminal_in_workspace(workspace),
        SidebarItem::Terminal { tab, .. } => app.focus_tab(tab),
        _ => return,
    }
    app.dirty = true;
}

pub(super) fn rename_focused(app: &mut CorvusApp) {
    if let Some(item) = app.sidebar.focus.clone() {
        app.start_inline_rename(&item);
    }
}

pub(super) fn close_focused(app: &mut CorvusApp) {
    match app.sidebar.focus.clone() {
        Some(SidebarItem::Workspace(workspace)) => {
            let (title, count) = app
                .workspace
                .space(workspace)
                .map(|space| (space.title.clone(), space.tabs.len()))
                .unwrap_or_default();
            let body = app.trf(
                keys::modal::MODAL_CLOSE_WORKSPACE_BODY,
                &[("title", &title), ("count", &count.to_string())],
            );
            app.modal = Some(confirm_modal(
                app.language,
                app.tr(keys::modal::MODAL_CLOSE_WORKSPACE_TITLE),
                &body,
                None,
                ConfirmAction::CloseWorkspace(workspace),
            ));
            app.dirty = true;
        }
        Some(SidebarItem::Terminal { tab, .. }) => {
            let title = app
                .workspace
                .tab(tab)
                .map(|tab| tab.title.clone())
                .unwrap_or_default();
            let body = app.trf(keys::modal::MODAL_CLOSE_TERMINAL_BODY, &[("title", &title)]);
            app.modal = Some(confirm_modal(
                app.language,
                app.tr(keys::modal::MODAL_CLOSE_TERMINAL_TITLE),
                &body,
                None,
                ConfirmAction::CloseTab(tab),
            ));
            app.dirty = true;
        }
        _ => {}
    }
}
