// SPDX-License-Identifier: GPL-3.0-or-later

//! Hovered button and sidebar item tooltip resolution.

use crate::app::state::CorvusApp;
use crate::geometry::Rect;
use crate::i18n::keys;
use crate::model::sidebar::SidebarItem;
use crate::ui::model::ChromeButton;

pub(super) fn button_target(app: &CorvusApp, button: ChromeButton) -> Option<(&'static str, Rect)> {
    let pair = match button {
        ChromeButton::SidebarToggle => (keys::chrome::BAR_SIDEBAR_TOGGLE, app.hit.sidebar_toggle),
        ChromeButton::NewWorkspace => (keys::chrome::BAR_NEW_WORKSPACE, app.hit.new_workspace),
        ChromeButton::NewTab => (keys::chrome::BAR_NEW_TAB, app.hit.new_tab),
        ChromeButton::ManageSsh => (keys::chrome::BAR_SSH, app.hit.manage_ssh),
        ChromeButton::SidebarNewWorkspace => (
            keys::chrome::BAR_NEW_WORKSPACE,
            app.hit.sidebar_new_workspace,
        ),
        ChromeButton::SidebarNewTerminal => {
            (keys::chrome::BAR_NEW_TAB, app.hit.sidebar_new_terminal)
        }
        ChromeButton::SidebarToggleAll => {
            (keys::chrome::BAR_SIDEBAR_TOGGLE, app.hit.sidebar_toggle_all)
        }
        ChromeButton::QuickOpen => (
            keys::chrome::PALETTE_CMD_QUICK_OPEN,
            app.hit.quick_open_button,
        ),
        ChromeButton::Files => (keys::chrome::PALETTE_CMD_FILES, app.hit.files_button),
        ChromeButton::Settings => (keys::chrome::PALETTE_CMD_SETTINGS, app.hit.settings_button),
        ChromeButton::Welcome => (keys::chrome::PALETTE_CMD_WELCOME, app.hit.welcome_button),
    };
    Some((pair.0, pair.1.unwrap_or(Rect::new(8, 8, 24, 24))))
}

pub(super) fn sidebar_target(app: &CorvusApp, item: &SidebarItem) -> Option<(String, Rect)> {
    let rect = app
        .hit
        .sidebar_items
        .iter()
        .find(|(_, candidate)| candidate == item)?
        .0;
    let raw = match item {
        SidebarItem::Workspace(id)
        | SidebarItem::WorkspaceToggle(id)
        | SidebarItem::WorkspaceNewTerminal(id) => app.workspace.space(*id)?.title.clone(),
        SidebarItem::Terminal { tab, .. } => {
            let title = app.workspace.tab(*tab)?.title.clone();
            let cwd = app
                .workspace
                .tab(*tab)
                .and_then(|tab| app.runtimes.get(&tab.active_pane))
                .and_then(|runtime| runtime.cwd.as_ref())
                .map(|path| path.display().to_string())
                .unwrap_or_default();
            if cwd.is_empty() {
                title
            } else {
                format!("{title} · {cwd}")
            }
        }
        SidebarItem::Favorite(index) | SidebarItem::Recent(index) => app
            .sidebar
            .favorites
            .get(*index)
            .or_else(|| app.sidebar.recent.get(*index))
            .map(|path| path.display().to_string())
            .unwrap_or_default(),
        SidebarItem::Ssh(name) => name.clone(),
        SidebarItem::Profile(index) => app.profiles.get(*index)?.name.clone(),
        SidebarItem::Session(pane) => app
            .workspace
            .spec(*pane)
            .map(|spec| spec.label())
            .unwrap_or_default(),
    };
    Some((raw, rect))
}
