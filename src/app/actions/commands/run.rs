// SPDX-License-Identifier: GPL-3.0-or-later

//! Command execution from shortcuts and the command palette.

use std::path::PathBuf;

use crate::model::palette::CommandAction;
use crate::model::pane::PaneSpec;
use crate::model::split::Axis;

use super::super::super::state::CorvusApp;

impl CorvusApp {
    /// Executes a palette or shortcut command.
    pub fn run_command(&mut self, action: CommandAction) {
        self.dismiss_overlays();
        match action {
            CommandAction::NewWorkspace => self.new_workspace(),
            CommandAction::CloseWorkspace => self.close_active_workspace(),
            CommandAction::NextWorkspace => self.cycle_workspace(false),
            CommandAction::PreviousWorkspace => self.cycle_workspace(true),
            CommandAction::NewTab => {
                if let Some(cwd) = self.active_cwd() {
                    self.open_folder_tab(cwd);
                } else {
                    self.open_default_tab();
                }
            }
            CommandAction::SplitColumns => {
                let spec = PaneSpec::local(self.active_cwd());
                self.split_active(Axis::Columns, spec);
            }
            CommandAction::SplitRows => {
                let spec = PaneSpec::local(self.active_cwd());
                self.split_active(Axis::Rows, spec);
            }
            CommandAction::ClosePane => self.close_active_pane(),
            CommandAction::CloseTab => self.close_active_tab(),
            CommandAction::NextTab => self.cycle_tab(false),
            CommandAction::PreviousTab => self.cycle_tab(true),
            CommandAction::ToggleSidebar => self.toggle_sidebar(),
            CommandAction::ManageSsh => self.open_ssh(),
            CommandAction::OpenPalette => self.open_palette(),
            CommandAction::OpenThemes => super::modals::open_theme_modal(self),
            CommandAction::ToggleZoom => self.toggle_zoom(),
            CommandAction::NextPane => self.cycle_pane(false),
            CommandAction::PreviousPane => self.cycle_pane(true),
            CommandAction::ExportScrollback => super::export::export_active_scrollback(self),
            CommandAction::PasteClipboard => self.paste_clipboard(),
            CommandAction::CopySelection => self.copy_selection(),
            CommandAction::ToggleCopyMode => self.toggle_copy_mode(),
            CommandAction::SearchScrollback => self.open_search(),
            CommandAction::OpenQuickOpen => self.open_quick_open(),
            CommandAction::OpenFilesPanel => self.open_files_panel(),
            CommandAction::OpenLauncher => self.open_launcher(),
            CommandAction::OpenFolderPicker => self.request_folder_picker(),
            CommandAction::OpenFilePicker => self.request_file_picker(),
            CommandAction::OpenSettings => self.open_settings(),
            CommandAction::OpenKeymap => self.open_keymap(),
            CommandAction::OpenWelcome => self.open_welcome(),
            CommandAction::ReopenClosed => {
                let _ = self.reopen_closed();
            }
            CommandAction::ManageLayouts => self.open_layouts_panel(),
            CommandAction::OpenDetachedSessions => self.open_detached_sessions(),
            CommandAction::ToggleFullscreen => self.toggle_fullscreen(),
            CommandAction::ToggleZen => self.toggle_zen(),
            CommandAction::Quit => {
                self.should_exit = true;
                self.persist();
            }
        }
        self.dirty = true;
    }

    /// Returns cwd of the active pane or the process working directory.
    #[must_use]
    pub fn active_cwd(&self) -> Option<PathBuf> {
        let tab = self.workspace.active()?;
        self.runtimes
            .get(&tab.active_pane)
            .and_then(|rt| rt.cwd.clone())
            .or_else(|| {
                self.workspace
                    .spec(tab.active_pane)
                    .and_then(|spec| spec.cwd.clone())
            })
            .or_else(|| std::env::current_dir().ok())
    }
}
