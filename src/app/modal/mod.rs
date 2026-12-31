// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal state definitions: SSH manager, theme panel, confirm and prompt.

mod edit;
mod open;
mod state;
mod view;

pub use edit::{ssh_field_value, ssh_set_field, theme_set_token, theme_token_value};
pub use open::{
    confirm_modal, edit_ssh, new_ssh_edit, rename_prompt, rename_workspace_prompt, ssh_modal,
    theme_modal,
};
pub use state::{ConfirmAction, ModalState, PromptPurpose, SshConfirmState};
pub use view::{ssh_view, theme_view};
