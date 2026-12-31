// SPDX-License-Identifier: GPL-3.0-or-later

//! CorvusApp construction from options, config, SSH collection and restore.

use std::collections::{BTreeMap, HashSet};
use std::time::Instant;

use crate::config::{self};
use crate::error::CorvusError;
use crate::model::sidebar::SidebarModel;
use crate::model::workspace::Workspace;
use crate::ssh::SshStore;
use crate::terminal::TerminalMetrics;
use crate::theme::ResolvedTheme;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;

use super::super::options::AppOptions;
use super::super::state::CorvusApp;
use super::startup::open_folder;

impl CorvusApp {
    /// Builds the app from options: loads config/state, restores or opens a tab.
    pub fn new(options: &AppOptions) -> Result<Self, CorvusError> {
        let config_path = config::config_path(options.config.as_deref())
            .map_err(|error| CorvusError::Config(error.to_string()))?;
        let config =
            config::load(&config_path).map_err(|error| CorvusError::Config(error.to_string()))?;
        let state_path = if options.smoke {
            std::env::temp_dir().join(format!("corvus-smoke-{}.toml", std::process::id()))
        } else {
            config::state_path(options.state.as_deref())
                .map_err(|error| CorvusError::State(error.to_string()))?
        };
        let ssh_store =
            SshStore::from_env().map_err(|error| CorvusError::Ssh(error.to_string()))?;
        let theme = ResolvedTheme::resolve(&config.theme);
        let profiles = config.shell_profiles();
        let ssh = ssh_store.collection(&config.ssh);
        let sidebar = SidebarModel {
            visible: config.ui.show_sidebar,
            ..SidebarModel::default()
        };
        let scale = 1.0;
        let metrics = TerminalMetrics::from_config(&config, scale);
        let fonts = UiFonts::new(scale);
        let mut app = Self {
            config,
            config_path,
            state_path,
            theme,
            scale,
            metrics,
            fonts,
            workspace: Workspace::new(),
            profiles,
            ssh_store,
            ssh,
            sidebar,
            runtimes: BTreeMap::new(),
            modal: None,
            context: None,
            palette: None,
            notice: None,
            search_focused: false,
            drag: None,
            hit: HitMap::default(),
            chrome_canvas: None,
            rendered_panes: HashSet::new(),
            dirty: true,
            should_exit: false,
            smoke: options.smoke,
            frames: 0,
            smoke_reported: false,
            pointer: (0.0, 0.0),
            modifiers: winit::keyboard::ModifiersState::empty(),
            started: Instant::now(),
            size: (1280, 800),
            last_smoke: None,
        };
        app.refresh_ssh();
        if options.smoke {
            app.setup_smoke();
            return Ok(app);
        }
        if app.config.restore.enabled {
            app.restore_state();
        }
        if let Some(dir) = options.open_dir.as_deref() {
            match open_folder(dir) {
                Ok(path) => app.open_folder_tab(path),
                Err(message) => app.notice = Some(message),
            }
        }
        app.ensure_tab();
        Ok(app)
    }
}
