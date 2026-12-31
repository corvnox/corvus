// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus model: workspace tabs/splits, panes, sidebar, widget, context and palette.

pub mod context;
pub mod ids;
pub mod palette;
pub mod pane;
pub mod profile;
pub mod sanitize;
pub mod sidebar;
pub mod split;
pub mod tab;
pub mod widget;
pub mod workspace;

pub use ids::{PaneId, SplitId, TabId, WorkspaceId};
pub use pane::{PaneSpec, PaneStatus, SessionKind};
pub use profile::ShellProfile;
pub use split::{Axis, PaneTree, SplitError};
pub use tab::Tab;
pub use workspace::Workspace;
