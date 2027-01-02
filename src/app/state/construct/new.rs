// SPDX-License-Identifier: GPL-3.0-or-later

//! CorvusApp construction: options, config, state paths and restore flow.

use super::super::super::options::AppOptions;
use super::super::super::state::CorvusApp;
use super::super::startup::open_folder;
use super::assemble::assemble;
use super::seed::Seed;
use crate::i18n::LanguageSetting;
use crate::model::sidebar::SidebarModel;
use crate::ssh::SshStore;
use crate::terminal::TerminalMetrics;
use crate::ui::fonts::UiFonts;
use crate::{config, error::CorvusError};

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
        let profiles = config.shell_profiles();
        let ssh = ssh_store.collection(&config.ssh);
        let sidebar = SidebarModel {
            visible: config.ui.show_sidebar,
            sidebar_width: config.ui.sidebar_width,
            ..SidebarModel::default()
        };
        let locale = std::env::var("LC_ALL")
            .or_else(|_| std::env::var("LC_MESSAGES"))
            .or_else(|_| std::env::var("LANG"))
            .ok();
        let language = LanguageSetting::resolve(config.language, locale.as_deref());
        let metrics = TerminalMetrics::from_config(&config, 1.0);
        let fonts = UiFonts::new(1.0);
        let mut app = assemble(Seed {
            config,
            config_path,
            state_path,
            language,
            metrics,
            fonts,
            profiles,
            ssh_store,
            ssh,
            sidebar,
            smoke: options.smoke,
        });
        app.refresh_ssh();
        if options.smoke {
            app.setup_smoke();
            return Ok(app);
        }
        let had_state = app.state_path.exists();
        if app.config.restore.enabled {
            app.restore_state();
        }
        if let Some(dir) = options.open_dir.as_deref() {
            match open_folder(dir, app.language) {
                Ok(path) => app.open_folder_tab(path),
                Err(message) => app.notice = Some(message),
            }
        }
        app.ensure_tab();
        if !options.smoke && (!had_state || !app.welcome_seen) {
            app.open_welcome();
        }
        Ok(app)
    }
}
