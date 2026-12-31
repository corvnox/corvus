// SPDX-License-Identifier: GPL-3.0-or-later

//! Confirm and prompt dialog paint views.

/// Confirmation dialog paint data.
pub struct ConfirmView {
    /// Dialog title.
    pub title: String,
    /// Body message.
    pub body: String,
    /// Optional command/argv preview.
    pub preview: Option<String>,
    /// Whether this is a destructive/confirmation-danger action.
    pub danger: bool,
}

/// Prompt dialog paint data.
pub struct PromptView {
    /// Dialog title.
    pub title: String,
    /// Current input value.
    pub value: String,
}
