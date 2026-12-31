// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the complete chrome paint model from app state.

use crate::model::widget::build_tab_widget;
use crate::ssh::ssh_visible;
use crate::ui::model::{ChromeModel, PaletteView, SidebarView, SplitView};

use super::super::state::CorvusApp;

impl CorvusApp {
    /// Builds the complete owned chrome paint model for the current frame.
    #[must_use]
    pub fn build_chrome_model(&self, width: u32, height: u32) -> ChromeModel {
        let regions = self.regions(width, height);
        let layout = self.active_split_layout(regions.panes);
        let panes = super::panes::build_panes(self, &layout);
        let active = self.workspace.active();
        let tabs = build_tab_widget(
            &self.workspace.tabs,
            &self.workspace.specs,
            self.workspace.active_tab,
            |pane| super::panes::cwd_for(self, pane),
            |pane| {
                self.runtimes
                    .get(&pane)
                    .map(|rt| rt.status)
                    .unwrap_or(crate::model::pane::PaneStatus::Pending)
            },
        );
        let sessions = super::sidebar::session_rows(self);
        let helper = self.ssh.helper.as_ref().map(std::path::PathBuf::from);
        let ssh_vis = ssh_visible(&self.config.ssh, self.ssh.profiles.len(), helper.as_deref());
        let mut sidebar_model = self.sidebar.clone();
        sidebar_model.visible = self.sidebar.visible;
        ChromeModel {
            width,
            height,
            scale: self.scale as f32,
            theme: self.display_theme(),
            ui: self.config.ui.clone(),
            layout: self.config.layout.clone(),
            sidebar: SidebarView {
                model: sidebar_model,
                ssh: self.ssh.clone(),
                profiles: self.profiles.clone(),
                sessions,
                search_focused: self.search_focused,
                ssh_visible: ssh_vis,
            },
            tabs,
            panes: SplitView {
                tab: self.workspace.active_tab,
                layout,
                active_pane: active.map(|tab| tab.active_pane),
                zoomed: active.is_some_and(|tab| tab.zoomed),
                panes,
            },
            modal: self
                .modal
                .as_ref()
                .map(|modal| super::modal::modal_view(self, modal)),
            context: self.context.clone(),
            palette: self.palette.as_ref().map(|state| {
                let matches = state.matches();
                PaletteView {
                    query: state.query.clone(),
                    items: matches
                        .iter()
                        .map(|command| (command.title.to_owned(), command.shortcut.to_owned()))
                        .collect(),
                    selected: state.selected.min(matches.len().saturating_sub(1)),
                }
            }),
            notice: self.notice.clone(),
        }
    }
}
