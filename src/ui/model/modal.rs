// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal dialog paint view variants.

use crate::ssh::SshProfileView;
use crate::theme::ThemePreset;

/// Modal view variants.
pub enum ModalView {
    /// SSH manager list/form/confirm.
    Ssh(SshView),
    /// Theme panel.
    Theme(ThemeView),
    /// Confirmation dialog.
    Confirm(ConfirmView),
    /// Single-line prompt dialog.
    Prompt(PromptView),
}

/// SSH manager paint data.
pub struct SshView {
    /// Loaded profile views.
    pub profiles: Vec<SshProfileView>,
    /// Selected list index.
    pub selected: Option<usize>,
    /// Edit form when editing.
    pub edit: Option<SshEditView>,
    /// Connect confirmation when present.
    pub confirm: Option<SshConfirmView>,
    /// Sanitized error message.
    pub error: Option<String>,
    /// Sanitized diagnostics.
    pub diagnostics: Vec<String>,
    /// Helper display label.
    pub helper: Option<String>,
}

/// SSH edit form display state.
pub struct SshEditView {
    /// Profile name (file stem).
    pub name: String,
    /// Label/value field pairs.
    pub fields: Vec<(String, String)>,
    /// Focused field index.
    pub focus: usize,
    /// Whether this is a new profile.
    pub is_new: bool,
}

/// SSH connect confirmation display state.
pub struct SshConfirmView {
    /// Profile name.
    pub name: String,
    /// Destination summary.
    pub destination: String,
    /// Strict argv preview line.
    pub preview: String,
}

/// Theme panel paint data.
pub struct ThemeView {
    /// Presets with selected flags.
    pub presets: Vec<(ThemePreset, bool)>,
    /// Selected preset.
    pub selected: ThemePreset,
    /// Token label/value pairs.
    pub tokens: Vec<(String, String)>,
    /// Focused token index.
    pub focus: Option<usize>,
    /// Sanitized error message.
    pub error: Option<String>,
}

/// Confirmation dialog paint data.
pub struct ConfirmView {
    /// Dialog title.
    pub title: String,
    /// Body message.
    pub body: String,
    /// Optional command/argv preview.
    pub preview: Option<String>,
}

/// Prompt dialog paint data.
pub struct PromptView {
    /// Dialog title.
    pub title: String,
    /// Current input value.
    pub value: String,
}
