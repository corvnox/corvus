// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal dialog and control nodes with localized accessible names.

use crate::i18n::{keys, text};
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::model::{ChromeModel, ModalView};

use super::super::super::model::{A11yNode, A11yRole};

pub(super) fn push_modal(nodes: &mut Vec<A11yNode>, model: &ChromeModel, hit: &HitMap) {
    let Some(modal) = &model.modal else {
        return;
    };
    let name = match modal {
        ModalView::Ssh(_) => text(model.lang, keys::a11y::A11Y_SSH_MANAGER),
        ModalView::Theme(_) => text(model.lang, keys::a11y::A11Y_THEME_PANEL),
        ModalView::Confirm(view) => view.title.as_str(),
        ModalView::Prompt(view) => view.title.as_str(),
    };
    nodes.push(A11yNode {
        id: String::from("modal"),
        role: A11yRole::Dialog,
        name: name.to_owned(),
        description: String::new(),
        expanded: None,
        selected: true,
        focused: true,
        bounds: None,
    });
    for (index, (rect, hit_kind)) in hit.modal.iter().enumerate() {
        nodes.push(A11yNode {
            id: format!("modal-control-{index}"),
            role: A11yRole::Button,
            name: modal_control_name(hit_kind, model),
            description: String::new(),
            expanded: None,
            selected: false,
            focused: false,
            bounds: Some(*rect),
        });
    }
}

fn modal_control_name(hit: &ModalHit, model: &ChromeModel) -> String {
    let key = match hit {
        ModalHit::Close => keys::common::COMMON_CLOSE,
        ModalHit::ConfirmNo
        | ModalHit::PromptCancel
        | ModalHit::SshCancel
        | ModalHit::SshConfirmNo => keys::common::COMMON_CANCEL,
        ModalHit::ConfirmYes | ModalHit::PromptSubmit | ModalHit::SshConfirmYes => {
            keys::common::COMMON_CONFIRM
        }
        ModalHit::SshSave | ModalHit::ThemeSave => keys::common::COMMON_SAVE,
        ModalHit::ThemeReset => keys::common::COMMON_RESET,
        ModalHit::ThemeImport => keys::common::COMMON_IMPORT,
        ModalHit::ThemeExport => keys::common::COMMON_EXPORT,
        ModalHit::ThemeRevert => keys::common::COMMON_REVERT,
        _ => keys::common::COMMON_ACCEPT,
    };
    text(model.lang, key).to_owned()
}
