// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level ChromeModel fields consumed by the paint layer.

use crate::config::{LayoutConfig, UiConfig};
use crate::model::context::ContextMenuState;
use crate::model::widget::TabWidgetSnapshot;
use crate::theme::ResolvedTheme;

use super::{ModalView, PaletteView, SidebarView, SplitView};

/// Everything the paint layer needs for one frame.
pub struct ChromeModel {
    /// Physical window width.
    pub width: u32,
    /// Physical window height.
    pub height: u32,
    /// DPI scale factor.
    pub scale: f32,
    /// Resolved theme tokens.
    pub theme: ResolvedTheme,
    /// Chrome geometry config.
    pub ui: UiConfig,
    /// Split divider hit config.
    pub layout: LayoutConfig,
    /// Sidebar state and derived lists.
    pub sidebar: SidebarView,
    /// Tab widget snapshot.
    pub tabs: TabWidgetSnapshot,
    /// Split panes for the active tab.
    pub panes: SplitView,
    /// Open modal view.
    pub modal: Option<ModalView>,
    /// Open context menu.
    pub context: Option<ContextMenuState>,
    /// Open command palette.
    pub palette: Option<PaletteView>,
    /// Transient notice toast.
    pub notice: Option<String>,
}
