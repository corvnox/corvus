// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH edit preload and duplicate actions from context menus.

use super::super::super::modal::{ModalState, edit_ssh};
use super::super::super::state::CorvusApp;
use crate::i18n::keys;

impl CorvusApp {
    /// Opens the SSH modal preloaded with an existing profile's edit form.
    pub fn open_ssh_edit(&mut self, name: &str) {
        self.open_ssh();
        self.ssh = self.ssh_store.collection(&self.config.ssh);
        match self.ssh_store.document(name) {
            Ok(doc) => {
                let selected = self
                    .ssh
                    .profiles
                    .iter()
                    .position(|profile| profile.name == name);
                if let Some(ModalState::Ssh(state)) = self.modal.as_mut() {
                    state.selected = selected;
                    state.edit = Some(edit_ssh(name, doc));
                }
            }
            Err(error) => {
                if let Some(ModalState::Ssh(state)) = self.modal.as_mut() {
                    state.error = Some(error.to_string());
                }
            }
        }
        self.dirty = true;
    }

    /// Duplicates an SSH profile under an unused `-copy` suffix name.
    pub fn duplicate_ssh(&mut self, source: &str) {
        let mut index = 1usize;
        let target = loop {
            let suffix = if index == 1 {
                String::from("-copy")
            } else {
                format!("-copy{index}")
            };
            let candidate = format!("{source}{suffix}");
            if self.ssh.find(&candidate).is_none() {
                break candidate;
            }
            index += 1;
            if index > 32 {
                self.notice = Some(
                    self.tr(keys::notice::NOTICE_PROFILE_DUPLICATE_FAILED)
                        .to_owned(),
                );
                return;
            }
        };
        match self.ssh_store.duplicate(source, &target) {
            Ok(()) => {
                self.refresh_ssh();
                self.notice = Some(self.trf(
                    keys::notice::NOTICE_PROFILE_DUPLICATED,
                    &[("target", &target)],
                ));
                self.persist();
            }
            Err(error) => {
                self.notice = Some(self.trf(
                    keys::notice::NOTICE_PROFILE_DUPLICATE_FAILED,
                    &[("error", &error.to_string())],
                ))
            }
        }
        self.dirty = true;
    }
}
