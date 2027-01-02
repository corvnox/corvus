// SPDX-License-Identifier: GPL-3.0-or-later

//! Confirmation and prompt modal state containers.

use std::path::PathBuf;

use crate::model::ids::{PaneId, TabId, WorkspaceId};

/// Pending action confirmed by the generic confirm dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfirmAction {
    /// Connect to an SSH profile after explicit confirmation.
    ConnectSsh(String),
    /// Delete an SSH profile after confirmation.
    DeleteSsh(String),
    /// Delete a favorite folder after confirmation.
    DeleteFavorite(usize),
    /// Delete a recent entry after confirmation.
    DeleteRecent(usize),
    /// Close the active pane.
    ClosePane,
    /// Close a workspace after confirmation.
    CloseWorkspace(WorkspaceId),
    /// Close a terminal tab after confirmation.
    CloseTab(TabId),
    /// Paste clipboard text into a pane after confirmation.
    PasteClipboard {
        /// Target pane.
        pane: PaneId,
        /// Clipboard text to paste.
        text: String,
    },
    /// Paste quoted text into a pane after confirmation.
    PastePath {
        /// Target pane.
        pane: PaneId,
        /// Quoted text to paste.
        text: String,
    },
    /// Open a file with the OS default application after confirmation.
    OpenWithSystem(PathBuf),
}

/// Generic confirmation dialog state.
#[derive(Clone, Debug)]
pub struct ConfirmState {
    /// Dialog title.
    pub title: String,
    /// Sanitized body text.
    pub body: String,
    /// Optional sanitized command preview.
    pub preview: Option<String>,
    /// Action dispatched on confirm.
    pub action: ConfirmAction,
}

/// Prompt purpose determining the submit action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PromptPurpose {
    /// Rename a workspace.
    RenameWorkspace(WorkspaceId),
    /// Rename a terminal tab.
    RenameTab(TabId),
    /// Edit a workspace accent color.
    WorkspaceAccent(WorkspaceId),
    /// Save the active workspace layout with a name.
    SaveLayout(WorkspaceId),
    /// Restore a saved workspace layout by name.
    RestoreLayout(WorkspaceId),
    /// Delete a saved workspace layout by name.
    DeleteLayout(WorkspaceId),
}

/// Single-line prompt dialog state.
#[derive(Clone, Debug)]
pub struct PromptState {
    /// Dialog title.
    pub title: String,
    /// Current input value.
    pub value: String,
    /// Action dispatched on submit.
    pub purpose: PromptPurpose,
}
