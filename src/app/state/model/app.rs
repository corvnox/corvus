// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus application state fields owned by the winit host.

use super::super::super::{modal::ModalState, palette::PaletteState, smoke::SmokeReport};
use super::{AnimState, DragState, ScrollState};
use crate::app::drag::{ChromeDragState, PendingClick};
use crate::app::inline::InlineRename;
use crate::config::CorvusConfig;
use crate::i18n::Language;
use crate::model::context::ContextMenuState;
use crate::model::ids::PaneId;
use crate::model::profile::ShellProfile;
use crate::model::sidebar::{SidebarItem, SidebarModel};
use crate::model::workspace::Workspace;
use crate::ssh::{SshCollection, SshStore};
use crate::state::PersistedLayout;
use crate::terminal::{PaneRuntime, TerminalMetrics};
use crate::theme::ResolvedTheme;
use crate::ui::{fonts::UiFonts, hit::HitMap, model::ChromeHover};
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::time::Instant;
use window::ui::Canvas;
use winit::keyboard::ModifiersState;

#[allow(missing_docs)]
pub struct CorvusApp {
    pub config: CorvusConfig,
    pub config_path: PathBuf,
    pub state_path: PathBuf,
    pub theme: ResolvedTheme,
    pub language: Language,
    pub scale: f64,
    pub metrics: TerminalMetrics,
    pub fonts: UiFonts,
    pub workspace: Workspace,
    pub profiles: Vec<ShellProfile>,
    pub ssh_store: SshStore,
    pub ssh: SshCollection,
    pub sidebar: SidebarModel,
    pub hover_sidebar: Option<SidebarItem>,
    pub last_sidebar_click: Option<(Instant, SidebarItem)>,
    pub hover: ChromeHover,
    pub chrome_drag: Option<ChromeDragState>,
    pub pending_click: Option<PendingClick>,
    pub inline_rename: Option<InlineRename>,
    pub runtimes: BTreeMap<PaneId, PaneRuntime>,
    pub modal: Option<ModalState>,
    pub context: Option<ContextMenuState>,
    pub palette: Option<PaletteState>,
    pub notice: Option<String>,
    pub search_focused: bool,
    pub drag: Option<DragState>,
    pub hit: HitMap,
    pub chrome_canvas: Option<Canvas>,
    pub rendered_panes: HashSet<PaneId>,
    pub dirty: bool,
    pub should_exit: bool,
    pub smoke: bool,
    pub frames: u64,
    pub smoke_reported: bool,
    pub pointer: (f64, f64),
    pub modifiers: ModifiersState,
    pub started: Instant,
    pub size: (u32, u32),
    pub last_smoke: Option<SmokeReport>,
    /// Saved workspace layouts.
    pub layouts: Vec<PersistedLayout>,
    pub anim: AnimState,
    pub scroll: ScrollState,
}
