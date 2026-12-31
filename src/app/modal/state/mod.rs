// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal state definitions: SSH manager, theme panel, confirm and prompt.

mod actions;
mod model;

pub use actions::{ConfirmAction, ConfirmState, PromptPurpose, PromptState};
pub use model::{ModalState, SshConfirmState, SshEditState, SshModalState, ThemeModalState};
