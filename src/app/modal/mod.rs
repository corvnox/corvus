// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal state definitions: SSH manager, theme panel, confirm and prompt.

mod dialogs;
mod edit;
mod open;
mod state;
mod theme_view;
mod view;

pub use dialogs::{
    accent_prompt, confirm_modal, delete_layout_prompt, rename_prompt, rename_workspace_prompt,
    restore_layout_prompt, save_layout_prompt,
};
pub use edit::{
    NUMERIC_COUNT, numeric_value, set_numeric, ssh_field_value, ssh_set_field, step_numeric,
    theme_set_token, theme_token_value,
};
pub use open::{edit_ssh, new_ssh_edit, ssh_modal, theme_modal};
pub use state::{ConfirmAction, ModalState, PromptPurpose, SshConfirmState};
pub use theme_view::theme_view;
pub use view::ssh_view;
