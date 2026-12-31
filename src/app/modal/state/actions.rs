// SPDX-License-Identifier: GPL-3.0-or-later

//! Confirmation and prompt modal state containers.

use crate::model::ids::TabId;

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
    /// Rename a tab.
    RenameTab(TabId),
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
