// SPDX-License-Identifier: GPL-3.0-or-later
//! Actions dispatched from contextual menus.
use crate::model::ids::{PaneId, TabId, WorkspaceId};
use crate::model::split::Axis;
use std::path::PathBuf;
/// Action produced by selecting a context menu item.
#[allow(missing_docs)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContextAction {
    OpenHere(PathBuf),
    SplitHere {
        path: PathBuf,
        axis: Axis,
    },
    CopyPath(PathBuf),
    AddFavorite(PathBuf),
    RemoveFavorite(usize),
    RemoveRecent(usize),
    ConnectSsh(String),
    EditSsh(String),
    DuplicateSsh(String),
    DeleteSsh(String),
    OpenProfile {
        index: usize,
        split: Option<Axis>,
    },
    FocusSession {
        tab: TabId,
        pane: PaneId,
    },
    ClosePane {
        tab: TabId,
        pane: PaneId,
    },
    NewTerminalInWorkspace(WorkspaceId),
    SplitWorkspace {
        workspace: WorkspaceId,
        axis: Axis,
    },
    RenameWorkspace(WorkspaceId),
    SetWorkspaceAccent(WorkspaceId),
    SaveWorkspaceLayout(WorkspaceId),
    RestoreWorkspaceLayout(WorkspaceId),
    DeleteWorkspaceLayout(WorkspaceId),
    CloseWorkspace(WorkspaceId),
    RenameTab(TabId),
    TogglePin(TabId),
    CloseTab(TabId),
    CopySelection(PaneId),
    PasteClipboard(PaneId),
    SplitPane {
        tab: TabId,
        pane: PaneId,
        axis: Axis,
    },
    ToggleZoomPane {
        tab: TabId,
        pane: PaneId,
    },
    DetachTab(TabId),
}
