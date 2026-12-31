// SPDX-License-Identifier: GPL-3.0-or-later

//! Owned chrome paint model built per frame by the app.

mod chrome;
mod drag_overlay;
mod hover;
mod modal;
mod palette;
mod panes;
mod sidebar;
mod theme_groups;
mod workspaces;

pub use crate::model::widget::{TabWidgetItem, TabWidgetSnapshot};
pub use chrome::ChromeModel;
pub use drag_overlay::{DragOverlay, DragOverlayKind};
pub use hover::{ChromeButton, ChromeHover};
pub use modal::{
    ConfirmView, ModalView, PromptView, SshConfirmView, SshEditView, SshView, ThemeView,
};
pub use palette::PaletteView;
pub use panes::{PanePaint, SplitView};
pub use sidebar::{
    InlineRenameView, SidebarRow, SidebarRowKind, SidebarTerminalRow, SidebarView,
    SidebarWorkspaceRow,
};
pub use theme_groups::THEME_GROUPS;
pub use workspaces::{WorkspaceTabItem, WorkspaceTabsView};
