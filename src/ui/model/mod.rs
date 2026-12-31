// SPDX-License-Identifier: GPL-3.0-or-later

//! Owned chrome paint model built per frame by the app.

mod chrome;
mod modal;
mod palette;
mod panes;
mod sidebar;

pub use crate::model::widget::{TabWidgetItem, TabWidgetSnapshot};
pub use chrome::ChromeModel;
pub use modal::{
    ConfirmView, ModalView, PromptView, SshConfirmView, SshEditView, SshView, ThemeView,
};
pub use palette::PaletteView;
pub use panes::{PanePaint, SplitView};
pub use sidebar::{SessionRow, SidebarView};
