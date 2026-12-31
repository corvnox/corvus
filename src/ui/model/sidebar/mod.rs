// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar paint input types and flattened workspace tree rows.

mod inline;
mod row;
mod terminal_row;
mod view;
mod workspace_row;

pub use inline::InlineRenameView;
pub use row::{SidebarRow, SidebarRowKind};
pub use terminal_row::SidebarTerminalRow;
pub use view::SidebarView;
pub use workspace_row::SidebarWorkspaceRow;
