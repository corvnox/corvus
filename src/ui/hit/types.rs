// SPDX-License-Identifier: GPL-3.0-or-later
//! Hit region record types for workspace/tab, divider and modal controls.
use crate::geometry::Rect;
use crate::model::ids::{SplitId, TabId, WorkspaceId};
use crate::model::split::Axis;
use crate::theme::ThemePreset;
/// Workspace top-bar slot with optional close button rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkspaceHit {
    /// Full workspace slot rectangle.
    pub rect: Rect,
    /// Workspace identifier.
    pub workspace: WorkspaceId,
    /// Close button rectangle when shown.
    pub close: Option<Rect>,
}

/// Terminal tab strip slot with optional close button rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabHit {
    /// Full tab rectangle.
    pub rect: Rect,
    /// Tab identifier.
    pub tab: TabId,
    /// Close button rectangle when shown.
    pub close: Option<Rect>,
}

/// Draggable divider hit rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DividerHit {
    /// Divider strip rectangle.
    pub rect: Rect,
    /// Split identifier.
    pub split: SplitId,
    /// Full split area for drag ratio math.
    pub area: Rect,
    /// Split orientation.
    pub axis: Axis,
}

/// Clickable controls inside modal dialogs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModalHit {
    /// Close/cancel the modal.
    Close,
    /// Select an SSH profile row.
    SshProfile(usize),
    /// Start new SSH profile form.
    SshNew,
    /// Edit selected SSH profile.
    SshEdit,
    /// Duplicate selected SSH profile.
    SshDuplicate,
    /// Delete selected SSH profile.
    SshDelete,
    /// Connect selected SSH profile.
    SshConnect,
    /// Save SSH form.
    SshSave,
    /// Cancel SSH edit form/confirmation back to list.
    SshCancel,
    /// Focus an SSH form field.
    SshField(usize),
    /// Confirm SSH connect.
    SshConfirmYes,
    /// Cancel SSH connect.
    SshConfirmNo,
    /// Select a theme preset.
    ThemePreset(ThemePreset),
    /// Focus a theme token field.
    ThemeToken(usize),
    /// Toggle a theme token group by index.
    ThemeGroup(usize),
    /// Focus a numeric theme field.
    ThemeNumeric(usize),
    /// Decrement a numeric theme field.
    ThemeNumericDec(usize),
    /// Increment a numeric theme field.
    ThemeNumericInc(usize),
    /// Import theme TOML from the bounded theme file.
    ThemeImport,
    /// Export theme TOML to the bounded theme file.
    ThemeExport,
    /// Revert to the originally saved theme.
    ThemeRevert,
    /// Save theme config.
    ThemeSave,
    /// Reset theme to defaults.
    ThemeReset,
    /// Confirm generic action.
    ConfirmYes,
    /// Cancel generic action.
    ConfirmNo,
    /// Submit prompt text.
    PromptSubmit,
    /// Cancel prompt.
    PromptCancel,
}
