// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout manager inline name editing and rename commit.

use crate::app::state::CorvusApp;
use crate::i18n::{format, keys};

use super::manage::clean_layout_name;
use super::panel_model::LayoutsEditKind;

impl CorvusApp {
    /// Appends one character to the active inline edit buffer.
    pub fn layouts_edit_push(&mut self, ch: char) {
        if ch.is_control() {
            return;
        }
        if let Some(state) = self.layouts_panel.as_mut()
            && let Some((_, buffer)) = state.edit.as_mut()
            && buffer.chars().count() < 64
        {
            buffer.push(ch);
            self.dirty = true;
        }
    }
    /// Removes one character from the inline edit buffer.
    pub fn layouts_edit_backspace(&mut self) {
        if let Some(state) = self.layouts_panel.as_mut()
            && let Some((_, buffer)) = state.edit.as_mut()
        {
            buffer.pop();
            self.dirty = true;
        }
    }

    /// Cancels the inline edit.
    pub fn layouts_edit_cancel(&mut self) {
        if let Some(state) = self.layouts_panel.as_mut() {
            state.edit = None;
            self.dirty = true;
        }
    }

    /// Commits the inline edit (save new or rename).
    pub fn layouts_edit_commit(&mut self) {
        let Some(state) = self.layouts_panel.as_mut() else {
            return;
        };
        let Some((kind, buffer)) = state.edit.take() else {
            return;
        };
        let Some(name) = clean_layout_name(&buffer) else {
            self.notice = Some(self.tr(keys::layout::LAYOUTS_INVALID).to_owned());
            return;
        };
        match kind {
            LayoutsEditKind::SaveNew => {
                let Some(workspace) = self.workspace.active_space else {
                    return;
                };
                self.save_workspace_layout(workspace, &name);
            }
            LayoutsEditKind::Rename(old) => self.rename_layout(&old, &name),
        }
        self.dirty = true;
    }

    fn rename_layout(&mut self, old: &str, new: &str) {
        let Some(workspace) = self.layouts_selected().and_then(|layout| layout.workspace) else {
            return;
        };
        if old == new {
            return;
        }
        if self
            .layouts
            .iter()
            .any(|item| item.workspace == Some(workspace) && item.name == new)
        {
            self.notice = Some(self.tr(keys::layout::LAYOUTS_INVALID).to_owned());
            return;
        }
        let Some(layout) = self
            .layouts
            .iter_mut()
            .find(|item| item.workspace == Some(workspace) && item.name == old)
        else {
            return;
        };
        layout.name = new.to_owned();
        if self.default_layout.as_deref() == Some(format!("{workspace}:{old}").as_str()) {
            self.default_layout = Some(format!("{workspace}:{new}"));
        }
        self.persist();
        self.notice = Some(format(
            self.language,
            keys::manager::LAYOUTS_RENAMED,
            &[("name", new)],
        ));
    }
}
