// SPDX-License-Identifier: GPL-3.0-or-later
//! Hit region record types for workspace/tab, divider and modal controls.
#![allow(missing_docs)]
use crate::geometry::Rect;
use crate::model::ids::{SplitId, TabId, WorkspaceId};
use crate::model::split::Axis;
use crate::theme::ThemePreset;
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkspaceHit {
    pub rect: Rect,
    pub workspace: WorkspaceId,
    pub close: Option<Rect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabHit {
    pub rect: Rect,
    pub tab: TabId,
    pub close: Option<Rect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DividerHit {
    pub rect: Rect,
    pub split: SplitId,
    pub area: Rect,
    pub axis: Axis,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModalHit {
    Close,
    SshProfile(usize),
    SshNew,
    SshEdit,
    SshDuplicate,
    SshDelete,
    SshConnect,
    SshSave,
    SshCancel,
    SshField(usize),
    SshConfirmYes,
    SshConfirmNo,
    ThemePreset(ThemePreset),
    ThemeToken(usize),
    ThemeGroup(usize),
    ThemeNumeric(usize),
    ThemeNumericDec(usize),
    ThemeNumericInc(usize),
    ThemeAnsi(usize),
    ThemeOption(usize),
    ThemeColorPick(usize),
    ThemeImport,
    ThemeExport,
    ThemeRevert,
    ThemeSave,
    ThemeReset,
    ConfirmYes,
    ConfirmNo,
    PromptSubmit,
    PromptCancel,
}
