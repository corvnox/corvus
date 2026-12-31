// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the complete chrome paint model from app state.

use crate::model::widget::build_tab_widget;
use crate::ssh::ssh_visible;
use crate::ui::model::{ChromeModel, SidebarView, SplitView, WorkspaceTabItem, WorkspaceTabsView};

use super::super::state::{CorvusApp, DragState};

impl CorvusApp {
    /// Builds the complete owned chrome paint model for the current frame.
    #[must_use]
    pub fn build_chrome_model(&self, width: u32, height: u32) -> ChromeModel {
        let regions = self.regions(width, height);
        let layout = self.active_split_layout(regions.panes);
        let panes = super::panes::build_panes(self, &layout);
        let active = self.workspace.active();
        let mut hover = self.hover;
        if let Some(DragState::Divider { split, .. }) = self.drag {
            hover.drag_divider = Some(split);
        }
        hover.sidebar_resizing = matches!(self.drag, Some(DragState::Sidebar { .. }));
        let workspaces = WorkspaceTabsView {
            items: self
                .workspace
                .spaces
                .iter()
                .map(|space| WorkspaceTabItem {
                    workspace: space.id,
                    title: space.title.clone(),
                    accent: space.accent.clone(),
                    active: self.workspace.active_space == Some(space.id),
                    attention: space.tabs.iter().any(|tab| tab.attention),
                    terminals: space.tabs.len(),
                    panes: space.pane_count(),
                })
                .collect(),
            active: self.workspace.active_space,
        };
        let tabs = build_tab_widget(
            self.workspace.tabs(),
            &self.workspace.specs,
            self.workspace.active_tab_id(),
            |pane| super::panes::cwd_for(self, pane),
            |pane| {
                self.runtimes
                    .get(&pane)
                    .map(|rt| rt.status)
                    .unwrap_or(crate::model::pane::PaneStatus::Pending)
            },
        );
        let rows = super::sidebar::build_rows(self);
        let inline = super::sidebar::inline_view(self);
        let helper = self.ssh.helper.as_ref().map(std::path::PathBuf::from);
        let ssh_vis = ssh_visible(&self.config.ssh, self.ssh.profiles.len(), helper.as_deref());
        let sidebar_model = self.sidebar.clone();
        let mut ui = self.config.ui.clone();
        ui.sidebar_width = self.sidebar.sidebar_width;
        ChromeModel {
            width,
            height,
            scale: self.scale as f32,
            theme: self.display_theme(),
            ui,
            layout: self.config.layout.clone(),
            sidebar: SidebarView {
                model: sidebar_model,
                ssh: self.ssh.clone(),
                profiles: self.profiles.clone(),
                rows,
                hover: self.hover_sidebar.clone(),
                inline_rename: inline,
                search_focused: self.search_focused,
                ssh_visible: ssh_vis,
            },
            workspaces,
            tabs,
            panes: SplitView {
                tab: self.workspace.active_tab_id(),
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
            palette: super::palette::palette_view(self),
            notice: self.notice.clone(),
            hover,
            drag: super::overlay::drag_overlay(self),
        }
    }
}
