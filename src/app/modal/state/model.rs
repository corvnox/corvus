// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal states for SSH manager, theme panel, confirm and prompt dialogs.

use crate::config::ThemeConfig;
use crate::ssh::ProfileDocument;

/// Active modal dialog state.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug)]
pub enum ModalState {
    /// SSH profile manager modal.
    Ssh(SshModalState),
    /// Corvus theme panel.
    Theme(ThemeModalState),
    /// Generic confirmation dialog.
    Confirm(super::ConfirmState),
    /// Single-line prompt dialog.
    Prompt(super::PromptState),
}

/// SSH manager modal state.
#[derive(Clone, Debug, Default)]
pub struct SshModalState {
    /// Selected list index.
    pub selected: Option<usize>,
    /// Edit form state when editing/creating.
    pub edit: Option<SshEditState>,
    /// Connect confirmation state when confirming.
    pub confirm: Option<SshConfirmState>,
    /// Sanitized error message.
    pub error: Option<String>,
}

/// SSH edit form state.
#[derive(Clone, Debug)]
pub struct SshEditState {
    /// Original profile name when editing an existing profile.
    pub original: Option<String>,
    /// Profile name (file stem).
    pub name: String,
    /// Working profile document.
    pub doc: ProfileDocument,
    /// Focused field index.
    pub focus: usize,
}

/// SSH connect confirmation state.
#[derive(Clone, Debug)]
pub struct SshConfirmState {
    /// Profile name.
    pub name: String,
    /// Sanitized destination summary.
    pub destination: String,
    /// Sanitized strict invocation preview.
    pub preview: String,
}

/// Theme panel modal state with working copy for live preview.
#[derive(Clone, Debug)]
pub struct ThemeModalState {
    /// Original saved theme for cancel.
    pub original: ThemeConfig,
    /// Working theme applied live.
    pub working: ThemeConfig,
    /// Focused token or numeric field index.
    pub focus: Option<usize>,
    /// Focused numeric control index when editing numerics.
    pub numeric_focus: Option<usize>,
    /// Collapsed group flags.
    pub collapsed: [bool; 6],
    /// Vertical scroll offset in logical pixels.
    pub scroll: i32,
    /// Sanitized validation error.
    pub error: Option<String>,
}

impl ModalState {
    /// Whether Escape should close the modal without side effects.
    #[must_use]
    pub fn is_ssh_edit(&self) -> bool {
        matches!(self, Self::Ssh(state) if state.edit.is_some() || state.confirm.is_some())
    }
}
