// SPDX-License-Identifier: GPL-3.0-or-later

//! Fields assembly for a freshly constructed CorvusApp.

use std::collections::{BTreeMap, HashSet};
use std::time::Instant;

use crate::app::state::model::{AnimState, ScrollState};
use crate::config::CorvusConfig;
use crate::i18n::Language;
use crate::model::sidebar::SidebarModel;
use crate::model::workspace::Workspace;
use crate::ssh::{SshCollection, SshStore};
use crate::terminal::TerminalMetrics;
use crate::theme::ResolvedTheme;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;

use super::super::CorvusApp;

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

pub(super) fn assemble(seed: Seed) -> CorvusApp {
    let now = Instant::now();
    let Seed {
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
        smoke,
    } = seed;
    CorvusApp {
        theme: ResolvedTheme::resolve(&config.theme),
        language,
        config,
        config_path,
        state_path,
        scale: 1.0,
        metrics,
        fonts,
        workspace: Workspace::new(),
        profiles,
        ssh_store,
        ssh,
        sidebar,
        hover_sidebar: None,
        last_sidebar_click: None,
        hover: Default::default(),
        chrome_drag: None,
        pending_click: None,
        inline_rename: None,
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
        smoke,
        frames: 0,
        smoke_reported: false,
        pointer: (0.0, 0.0),
        modifiers: winit::keyboard::ModifiersState::empty(),
        started: now,
        size: (1280, 800),
        last_smoke: None,
        layouts: Vec::new(),
        anim: AnimState::new(now),
        scroll: ScrollState::default(),
    }
}
