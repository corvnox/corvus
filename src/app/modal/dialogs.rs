// SPDX-License-Identifier: GPL-3.0-or-later

//! Confirmation, prompt and layout dialog constructors.

use crate::i18n::{Language, keys, text};
use crate::model::ids::{TabId, WorkspaceId};
use crate::model::sanitize::sanitize_or;

use super::state::{ConfirmAction, ConfirmState, ModalState, PromptPurpose, PromptState};

/// Opens a generic confirmation dialog.
#[must_use]
pub fn confirm_modal(
    lang: Language,
    title: &str,
    body: &str,
    preview: Option<String>,
    action: ConfirmAction,
) -> ModalState {
    let fallback = text(lang, keys::common::COMMON_CONFIRM);
    ModalState::Confirm(ConfirmState {
        title: sanitize_or(title, 80, fallback),
        body: sanitize_or(body, 400, ""),
        preview,
        action,
    })
}

/// Opens a rename-workspace prompt.
#[must_use]
pub fn rename_workspace_prompt(
    workspace: WorkspaceId,
    current: &str,
    lang: Language,
) -> ModalState {
    ModalState::Prompt(PromptState {
        title: text(lang, keys::modal::MODAL_RENAME_WORKSPACE).to_owned(),
        value: current.to_owned(),
        purpose: PromptPurpose::RenameWorkspace(workspace),
    })
}

/// Opens a rename-tab prompt.
#[must_use]
pub fn rename_prompt(tab: TabId, current: &str, lang: Language) -> ModalState {
    ModalState::Prompt(PromptState {
        title: text(lang, keys::modal::MODAL_RENAME_TAB).to_owned(),
        value: current.to_owned(),
        purpose: PromptPurpose::RenameTab(tab),
    })
}

/// Opens a workspace accent prompt preloaded with the current accent.
#[must_use]
pub fn accent_prompt(workspace: WorkspaceId, current: Option<&str>, lang: Language) -> ModalState {
    ModalState::Prompt(PromptState {
        title: text(lang, keys::modal::MODAL_RENAME_ACCENT).to_owned(),
        value: current.unwrap_or("").to_owned(),
        purpose: PromptPurpose::WorkspaceAccent(workspace),
    })
}

/// Opens a named prompt for saving a workspace layout.
#[must_use]
pub fn save_layout_prompt(workspace: WorkspaceId, current: &str, lang: Language) -> ModalState {
    ModalState::Prompt(PromptState {
        title: text(lang, keys::layout::LAYOUTS_SAVE).to_owned(),
        value: current.to_owned(),
        purpose: PromptPurpose::SaveLayout(workspace),
    })
}

/// Opens a named prompt for restoring a saved workspace layout.
#[must_use]
pub fn restore_layout_prompt(workspace: WorkspaceId, current: &str, lang: Language) -> ModalState {
    ModalState::Prompt(PromptState {
        title: text(lang, keys::layout::LAYOUTS_RESTORE).to_owned(),
        value: current.to_owned(),
        purpose: PromptPurpose::RestoreLayout(workspace),
    })
}

/// Opens a named prompt for deleting a saved workspace layout.
#[must_use]
pub fn delete_layout_prompt(workspace: WorkspaceId, current: &str, lang: Language) -> ModalState {
    ModalState::Prompt(PromptState {
        title: text(lang, keys::layout::LAYOUTS_DELETE).to_owned(),
        value: current.to_owned(),
        purpose: PromptPurpose::DeleteLayout(workspace),
    })
}
