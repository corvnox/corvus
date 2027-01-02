// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the complete chrome paint model from app state.

use crate::app::drag::PendingClick;
use crate::ui::model::{ChromeModel, SplitView};

use super::super::state::{CorvusApp, DragState};

impl CorvusApp {
    /// Builds the complete owned chrome paint model for the current frame.
    #[must_use]
    pub fn build_chrome_model(&self, width: u32, height: u32) -> ChromeModel {
        let regions = self.regions(width, height);
        let layout = self.active_split_layout(regions.panes);
        let text = super::text::text_overlay(self, &layout);
        let panes = super::panes::build_panes(self, &layout);
        let active = self.workspace.active();
        let mut hover = self.hover;
        if let Some(DragState::Divider { split, .. }) = self.drag {
            hover.drag_divider = Some(split);
        }
        hover.sidebar_resizing = matches!(self.drag, Some(DragState::Sidebar { .. }));
        let dragging = self.chrome_drag.as_ref().is_some_and(|drag| drag.active);
        if !dragging {
            match &self.pending_click {
                Some(PendingClick::Workspace(id)) => hover.pressed_workspace = Some(*id),
                Some(PendingClick::Tab(id)) => hover.pressed_tab = Some(*id),
                _ => {}
            }
        }
        let mut ui = self.config.ui.clone();
        ui.sidebar_width = self.sidebar.sidebar_width;
        ChromeModel {
            width,
            height,
            scale: self.scale as f32,
            lang: self.language,
            motion: self.motion_frame(),
            pointer: (self.pointer.0 as f32, self.pointer.1 as f32),
            theme: self.display_theme(),
            ui,
            layout: self.config.layout.clone(),
            sidebar: super::chrome_parts::sidebar(self),
            workspaces: super::chrome_parts::workspaces(self),
            tabs: super::chrome_parts::tabs(self),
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
            notices: super::chrome_parts::notices(self),
            hover,
            drag: super::overlay::drag_overlay(self),
            workspace_scroll: self.scroll.workspace,
            tab_scroll: self.scroll.tab,
            text,
            files: super::files::files_view(self),
            settings: super::settings::settings_view(self),
            focus_area: effective_focus(self),
            tooltip: super::tooltip::tooltip_view(self),
            welcome: super::welcome::welcome_view(self),
            layouts: super::layouts::layouts_view(self),
            detached: super::detached::detached_view(self),
            zen: self.zen,
        }
    }
}

fn effective_focus(app: &CorvusApp) -> crate::app::state::FocusArea {
    use crate::app::state::FocusArea;
    let overlay = app.modal.is_some()
        || app.palette.is_some()
        || app.files.is_some()
        || app.settings.is_some()
        || app.context.is_some();
    if overlay && !app.smoke {
        FocusArea::Overlay
    } else if app.sidebar.keyboard_focused {
        FocusArea::Sidebar
    } else {
        app.focus_area
    }
}
