// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab and workspace-accent/layout context actions.

use crate::app::modal::{
    accent_prompt, delete_layout_prompt, rename_prompt, restore_layout_prompt, save_layout_prompt,
};
use crate::model::context::ContextAction;

use crate::app::state::CorvusApp;

/// Dispatches tab and workspace-layout context actions.
pub(super) fn dispatch(app: &mut CorvusApp, action: &ContextAction) -> bool {
    match action {
        ContextAction::SetWorkspaceAccent(workspace) => {
            let workspace = *workspace;
            let current = app
                .workspace
                .space(workspace)
                .and_then(|space| space.accent.clone());
            app.modal = Some(accent_prompt(workspace, current.as_deref(), app.language));
        }
        ContextAction::SaveWorkspaceLayout(workspace) => {
            let workspace = *workspace;
            let current = format!("Layout {}", app.layouts.len() + 1);
            app.modal = Some(save_layout_prompt(workspace, &current, app.language));
        }
        ContextAction::RestoreWorkspaceLayout(workspace) => {
            let workspace = *workspace;
            let current = app.latest_layout_name(workspace).unwrap_or("").to_owned();
            app.modal = Some(restore_layout_prompt(workspace, &current, app.language));
        }
        ContextAction::DeleteWorkspaceLayout(workspace) => {
            let workspace = *workspace;
            let current = app.latest_layout_name(workspace).unwrap_or("").to_owned();
            app.modal = Some(delete_layout_prompt(workspace, &current, app.language));
        }
        ContextAction::RenameTab(tab) => {
            let tab = *tab;
            let title = app
                .workspace
                .tab(tab)
                .map(|tab| tab.title.clone())
                .unwrap_or_default();
            app.modal = Some(rename_prompt(tab, &title, app.language));
        }
        ContextAction::TogglePin(tab) => app.toggle_pin(*tab),
        ContextAction::CloseTab(tab) => app.close_tab(*tab),
        ContextAction::DetachTab(tab) => app.detach_tab(*tab),
        _ => return false,
    }
    true
}
