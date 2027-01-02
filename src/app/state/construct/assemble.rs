// SPDX-License-Identifier: GPL-3.0-or-later

//! Fields assembly for a freshly constructed CorvusApp.

use std::collections::{BTreeMap, HashSet};
use std::time::Instant;

use crate::app::state::model::{AnimState, FocusArea, ScrollState};
use crate::app::text::TextState;
use crate::model::workspace::Workspace;
use crate::theme::ResolvedTheme;
use crate::ui::hit::HitMap;

use super::super::CorvusApp;
use super::seed::Seed;

pub(super) fn assemble(seed: Seed) -> CorvusApp {
    let now = Instant::now();
    let appearance = crate::platform::detect_system_appearance();
    let system_high_contrast = crate::platform::detect_high_contrast();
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
        theme: ResolvedTheme::resolve_with_appearance(&config.theme, appearance),
        appearance,
        system_high_contrast,
        fullscreen: false,
        zen: false,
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
        recent_actions: Vec::new(),
        files: None,
        file_index: None,
        settings: None,
        focus_area: FocusArea::Pane,
        window_pos: None,
        default_layout: None,
        closed_items: Vec::new(),
        welcome: None,
        welcome_seen: false,
        layouts_panel: None,
        detached: None,
        anim: AnimState::new(now),
        scroll: ScrollState::default(),
        text: TextState::default(),
    }
}
