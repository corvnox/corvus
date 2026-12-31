// SPDX-License-Identifier: GPL-3.0-or-later

//! Building modal paint views from app modal state.

use crate::ui::model::{ConfirmView, ModalView, PromptView};

use super::super::modal::{ModalState, ssh_view, theme_view};
use super::super::state::CorvusApp;

pub(super) fn modal_view(app: &CorvusApp, modal: &ModalState) -> ModalView {
    match modal {
        ModalState::Ssh(state) => ModalView::Ssh(ssh_view(state, &app.ssh)),
        ModalState::Theme(state) => ModalView::Theme(theme_view(state)),
        ModalState::Confirm(state) => ModalView::Confirm(ConfirmView {
            title: state.title.clone(),
            body: state.body.clone(),
            preview: state.preview.clone(),
        }),
        ModalState::Prompt(state) => ModalView::Prompt(PromptView {
            title: state.title.clone(),
            value: state.value.clone(),
        }),
    }
}
