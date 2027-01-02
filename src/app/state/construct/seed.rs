// SPDX-License-Identifier: GPL-3.0-or-later

//! Startup dependency seed passed into app assembly.

use crate::config::CorvusConfig;
use crate::i18n::Language;
use crate::model::sidebar::SidebarModel;
use crate::ssh::{SshCollection, SshStore};
use crate::terminal::TerminalMetrics;
use crate::ui::fonts::UiFonts;

/// Startup dependencies used to assemble app state.
pub(super) struct Seed {
    pub config: CorvusConfig,
    pub config_path: std::path::PathBuf,
    pub state_path: std::path::PathBuf,
    pub language: Language,
    pub metrics: TerminalMetrics,
    pub fonts: UiFonts,
    pub profiles: Vec<crate::model::profile::ShellProfile>,
    pub ssh_store: SshStore,
    pub ssh: SshCollection,
    pub sidebar: SidebarModel,
    pub smoke: bool,
}
