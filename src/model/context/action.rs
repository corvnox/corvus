// SPDX-License-Identifier: GPL-3.0-or-later

//! Actions dispatched from contextual menus.

use std::path::PathBuf;

use crate::model::ids::{PaneId, TabId, WorkspaceId};
use crate::model::split::Axis;

/// Action produced by selecting a context menu item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContextAction {
    /// Open a local folder as a new tab ("Abrir Corvnox aqui").
    OpenHere(PathBuf),
    /// Split the focused pane opening the folder here.
    SplitHere {
        /// Folder path for the new pane.
        path: PathBuf,
        /// Split orientation.
        axis: Axis,
    },
    /// Copy a path to the clipboard.
    CopyPath(PathBuf),
    /// Add a folder to favorites.
    AddFavorite(PathBuf),
    /// Remove a favorite entry.
    RemoveFavorite(usize),
    /// Remove a recent entry.
    RemoveRecent(usize),
    /// Connect to an SSH profile (requires confirmation).
    ConnectSsh(String),
    /// Open the SSH manager editing this profile.
    EditSsh(String),
    /// Duplicate an SSH profile under a new name.
    DuplicateSsh(String),
    /// Delete an SSH profile (requires confirmation).
    DeleteSsh(String),
    /// Open a local shell profile as a tab or split.
    OpenProfile {
        /// Profile index.
        index: usize,
        /// Split orientation when splitting; `None` opens a new tab.
        split: Option<Axis>,
    },
    /// Focus an existing session pane.
    FocusSession {
        /// Owning tab.
        tab: TabId,
        /// Pane id.
        pane: PaneId,
    },
    /// Close an existing terminal pane.
    ClosePane {
        /// Owning tab.
        tab: TabId,
        /// Pane id.
        pane: PaneId,
    },
    /// Open a new terminal tab in a specific workspace.
    NewTerminalInWorkspace(WorkspaceId),
    /// Split the active pane of a specific workspace.
    SplitWorkspace {
        /// Target workspace.
        workspace: WorkspaceId,
        /// Split orientation.
        axis: Axis,
    },
    /// Rename a workspace.
    RenameWorkspace(WorkspaceId),
    /// Edit the workspace accent color.
    SetWorkspaceAccent(WorkspaceId),
    /// Save the active layout of a workspace.
    SaveWorkspaceLayout(WorkspaceId),
    /// Restore the saved layout of a workspace.
    RestoreWorkspaceLayout(WorkspaceId),
    /// Delete a saved layout of a workspace.
    DeleteWorkspaceLayout(WorkspaceId),
    /// Close a workspace.
    CloseWorkspace(WorkspaceId),
    /// Rename a terminal tab.
    RenameTab(TabId),
    /// Toggle pin state of a tab.
    TogglePin(TabId),
    /// Close a tab.
    CloseTab(TabId),
    /// Detach a tab session.
    DetachTab(TabId),
}
