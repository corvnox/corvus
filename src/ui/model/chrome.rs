// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level ChromeModel fields consumed by the paint layer.

use crate::config::{LayoutConfig, UiConfig};
use crate::model::context::ContextMenuState;
use crate::model::widget::TabWidgetSnapshot;
use crate::theme::ResolvedTheme;

use super::{
    ChromeHover, DetachedView, DragOverlay, FilesView, FocusArea, LayoutsView, ModalView,
    MotionFrame, PaletteView, SettingsView, SidebarView, SplitView, TextOverlay, TooltipView,
    WelcomeView, WorkspaceTabsView,
};

/// Everything the paint layer needs for one frame.
pub struct ChromeModel {
    /// Physical window width.
    pub width: u32,
    /// Physical window height.
    pub height: u32,
    /// DPI scale factor.
    pub scale: f32,
    /// Active UI language.
    pub lang: crate::i18n::Language,
    /// Motion phase values for this frame.
    pub motion: MotionFrame,
    /// Pointer position in physical pixels.
    pub pointer: (f32, f32),
    /// Resolved theme tokens.
    pub theme: ResolvedTheme,
    /// Chrome geometry config.
    pub ui: UiConfig,
    /// Split divider hit config.
    pub layout: LayoutConfig,
    /// Sidebar state and derived lists.
    pub sidebar: SidebarView,
    /// Top workspace bar view.
    pub workspaces: WorkspaceTabsView,
    /// Terminal tab widget snapshot for the active workspace.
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
    /// Stacked recent notices toasts.
    pub notices: Vec<String>,
    /// Pointer hover and drag visual state.
    pub hover: ChromeHover,
    /// Active drop target overlay when dragging.
    pub drag: Option<DragOverlay>,
    /// Workspace bar horizontal scroll offset in physical pixels.
    pub workspace_scroll: i32,
    /// Terminal tab strip horizontal scroll offset in physical pixels.
    pub tab_scroll: i32,
    /// Terminal text selection, search and scrollbar overlays.
    pub text: TextOverlay,
    /// Open workspace files panel.
    pub files: Option<FilesView>,
    /// Open settings / keymap overlay.
    pub settings: Option<SettingsView>,
    /// Focused chrome area for focus rings.
    pub focus_area: FocusArea,
    /// Hovered control tooltip when the delay elapsed.
    pub tooltip: Option<TooltipView>,
    /// Open welcome / first-run overlay.
    pub welcome: Option<WelcomeView>,
    /// Open visual layout manager overlay.
    pub layouts: Option<LayoutsView>,
    /// Open detached sessions overlay.
    pub detached: Option<DetachedView>,
    /// Zen mode hides all chrome keeping panes and shortcuts.
    pub zen: bool,
}
