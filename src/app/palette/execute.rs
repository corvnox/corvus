// SPDX-License-Identifier: GPL-3.0-or-later

//! Executing selected palette/quick-open actions and recording recents.

use crate::app::state::CorvusApp;
use crate::model::palette::PaletteAction;

use super::state::PaletteState;

impl CorvusApp {
    /// Opens the global quick-open palette.
    pub fn open_quick_open(&mut self) {
        self.refresh_workspace_index();
        self.context = None;
        self.modal = None;
        self.files = None;
        self.welcome = None;
        self.layouts_panel = None;
        self.detached = None;
        self.palette = Some(PaletteState::quick_open());
        self.begin_overlay_motion();
        self.dirty = true;
    }

    /// Opens the new terminal launcher and file picker.
    pub fn open_launcher(&mut self) {
        self.context = None;
        self.modal = None;
        self.files = None;
        self.welcome = None;
        self.layouts_panel = None;
        self.detached = None;
        self.palette = Some(PaletteState::launcher());
        self.begin_overlay_motion();
        self.dirty = true;
    }

    /// Executes the selected palette entry (if enabled) and records recents.
    pub fn palette_execute_selected(&mut self) {
        let Some(entry) = self.palette_selected() else {
            self.palette = None;
            self.dirty = true;
            return;
        };
        if !entry.enabled {
            return;
        }
        self.record_recent_action(&entry.id);
        self.palette = None;
        self.execute_palette_action(entry.action);
        self.persist();
        self.dirty = true;
    }

    /// Selects a palette row by index and attempts to execute it.
    pub fn palette_click(&mut self, index: usize) {
        if let Some(state) = self.palette.as_mut() {
            state.selected = index;
        }
        self.palette_execute_selected();
    }

    /// Executes one palette/welcome action directly.
    pub fn execute_palette_action(&mut self, action: PaletteAction) {
        match action {
            PaletteAction::Command(command) => self.run_command(command),
            PaletteAction::FocusWorkspace(workspace) => self.focus_workspace(workspace),
            PaletteAction::FocusTab(tab) => {
                if let Some(workspace) = self.workspace.space_of_tab(tab) {
                    self.focus_workspace(workspace);
                }
                self.focus_tab(tab);
            }
            PaletteAction::OpenSsh(name) => self.request_ssh_connect(&name),
            PaletteAction::OpenProfile(index) => {
                self.open_profile(index, None);
            }
            PaletteAction::OpenFolder(path) => self.open_folder_tab(path),
            PaletteAction::RestoreLayout { workspace, name } => {
                self.focus_workspace(workspace);
                self.restore_workspace_layout(workspace, &name);
            }
            PaletteAction::OpenFile(path) => self.open_file_preview(path),
            PaletteAction::BrowseFolder(path) => {
                self.open_files_panel_root(&path, crate::app::files::FilesMode::Browse);
            }
            PaletteAction::PickFolder => {
                self.pick_folder_with(&crate::platform::SystemDialog::from_env())
            }
            PaletteAction::PickFile => {
                self.pick_file_with(&crate::platform::SystemDialog::from_env())
            }
        }
    }
}
