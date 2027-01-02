// SPDX-License-Identifier: GPL-3.0-or-later

//! Owned chrome paint model built per frame by the app.

mod chrome;
mod detached;
mod dialog;
mod drag_overlay;
mod files;
mod focus;
mod hover;
mod layouts;
mod modal;
mod motion;
mod palette;
mod panes;
mod settings;
mod sidebar;
mod text;
mod theme_groups;
mod tooltip;
mod welcome;
mod workspaces;

pub use crate::model::widget::{TabWidgetItem, TabWidgetSnapshot};
pub use chrome::ChromeModel;
pub use detached::{DetachedRowView, DetachedView};
pub use dialog::{ConfirmView, PromptView};
pub use drag_overlay::{DragOverlay, DragOverlayKind};
pub use files::{
    FilesPreviewView, FilesRowView, FilesView, PreviewLineView, PreviewSpanKind, PreviewSpanView,
};
pub use focus::FocusArea;
pub use hover::{ChromeButton, ChromeHover};
pub use layouts::{LayoutsRowView, LayoutsView};
pub use modal::{ModalView, SshConfirmView, SshEditView, SshView, ThemeView};
pub use motion::MotionFrame;
pub use palette::{PaletteItem, PaletteView};
pub use panes::{PanePaint, SplitView};
pub use settings::{SettingsRowView, SettingsView};
pub use sidebar::{
    InlineRenameView, SidebarRow, SidebarRowKind, SidebarTerminalRow, SidebarView,
    SidebarWorkspaceRow,
};
pub use text::{ScrollbarView, SearchBarView, TextOverlay};
pub use theme_groups::THEME_GROUPS;
pub use tooltip::TooltipView;
pub use welcome::{WelcomeRowView, WelcomeView};
pub use workspaces::{WorkspaceTabItem, WorkspaceTabsView};
