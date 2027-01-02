// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus application state fields owned by the winit host.

use super::super::super::{
    modal::ModalState, palette::PaletteState, smoke::SmokeReport, text::TextState,
};
use super::{AnimState, DragState, FocusArea, ScrollState};
use crate::app::detached::DetachedState;
use crate::app::drag::{ChromeDragState, PendingClick};
use crate::app::files::FilesPanelState;
use crate::app::inline::InlineRename;
use crate::app::layouts::LayoutsPanelState;
use crate::app::reopen::ClosedItem;
use crate::app::settings::SettingsState;
use crate::app::welcome::WelcomeState;
use crate::config::CorvusConfig;
use crate::i18n::Language;
use crate::model::context::ContextMenuState;
use crate::model::ids::PaneId;
use crate::model::profile::ShellProfile;
use crate::model::sidebar::{SidebarItem, SidebarModel};
use crate::model::workspace::Workspace;
use crate::platform::SystemAppearance;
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
    pub appearance: SystemAppearance,
    pub system_high_contrast: bool,
    pub fullscreen: bool,
    pub zen: bool,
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
    pub layouts: Vec<PersistedLayout>,
    pub recent_actions: Vec<String>,
    pub files: Option<FilesPanelState>,
    pub file_index: Option<crate::files::WorkspaceIndex>,
    pub settings: Option<SettingsState>,
    pub focus_area: FocusArea,
    pub window_pos: Option<(i32, i32)>,
    pub default_layout: Option<String>,
    pub closed_items: Vec<ClosedItem>,
    pub welcome: Option<WelcomeState>,
    pub welcome_seen: bool,
    pub layouts_panel: Option<LayoutsPanelState>,
    pub detached: Option<DetachedState>,
    pub anim: AnimState,
    pub scroll: ScrollState,
    pub text: TextState,
}
