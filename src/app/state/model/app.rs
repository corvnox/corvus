// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus application state fields owned by the winit host.

use super::super::super::{modal::ModalState, palette::PaletteState, smoke::SmokeReport};
use super::DragState;
use crate::app::drag::{ChromeDragState, PendingClick};
use crate::app::inline::InlineRename;
use crate::config::CorvusConfig;
use crate::model::context::ContextMenuState;
use crate::model::ids::PaneId;
use crate::model::profile::ShellProfile;
use crate::model::sidebar::{SidebarItem, SidebarModel};
use crate::model::workspace::Workspace;
use crate::ssh::{SshCollection, SshStore};
use crate::terminal::{PaneRuntime, TerminalMetrics};
use crate::theme::ResolvedTheme;
use crate::ui::{fonts::UiFonts, hit::HitMap, model::ChromeHover};
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::time::Instant;
use window::ui::Canvas;
use winit::keyboard::ModifiersState;

/// Complete Corvus application state owned by the winit host.
#[allow(missing_docs)]
pub struct CorvusApp {
    pub config: CorvusConfig,
    /// Resolved config file path.
    pub config_path: PathBuf,
    /// Separate persisted state file path.
    pub state_path: PathBuf,
    /// Current resolved theme tokens.
    pub theme: ResolvedTheme,
    /// Current DPI scale factor.
    pub scale: f64,
    /// Shared terminal metrics/glyphs/renderer.
    pub metrics: TerminalMetrics,
    /// System UI fonts.
    pub fonts: UiFonts,
    /// Tabs, splits and pane specifications.
    pub workspace: Workspace,
    /// Configured local shell profiles.
    pub profiles: Vec<ShellProfile>,
    /// SSH profile store rooted at the shared config directory.
    pub ssh_store: SshStore,
    /// Loaded SSH profile views and diagnostics.
    pub ssh: SshCollection,
    /// Sidebar model state.
    pub sidebar: SidebarModel,
    /// Currently hovered sidebar item.
    pub hover_sidebar: Option<SidebarItem>,
    /// Last sidebar click for double-click rename detection.
    pub last_sidebar_click: Option<(Instant, SidebarItem)>,
    /// Persistent pointer hover for chrome controls.
    pub hover: ChromeHover,
    pub chrome_drag: Option<ChromeDragState>,
    pub pending_click: Option<PendingClick>,
    pub inline_rename: Option<InlineRename>,
    /// Live pane runtimes keyed by pane id.
    pub runtimes: BTreeMap<PaneId, PaneRuntime>,
    /// Open modal dialog state.
    pub modal: Option<ModalState>,
    /// Open context menu state.
    pub context: Option<ContextMenuState>,
    /// Open command palette state.
    pub palette: Option<PaletteState>,
    /// Transient notice toast text.
    pub notice: Option<String>,
    /// Whether the sidebar search field owns keyboard input.
    pub search_focused: bool,
    /// Active divider drag.
    pub drag: Option<DragState>,
    /// Hit regions from the last painted frame.
    pub hit: HitMap,
    /// Last painted chrome canvas.
    pub chrome_canvas: Option<Canvas>,
    /// Panes rendered during the current frame (GPU upload dirty set).
    pub rendered_panes: HashSet<PaneId>,
    /// Whether chrome/pane state needs repaint and redraw.
    pub dirty: bool,
    /// Request window exit.
    pub should_exit: bool,
    /// Smoke verification mode.
    pub smoke: bool,
    /// Number of presented frames (host increments).
    pub frames: u64,
    /// Whether the smoke success line was already emitted.
    pub smoke_reported: bool,
    /// Last pointer position in physical pixels.
    pub pointer: (f64, f64),
    /// Modifier state snapshot for mouse mapping.
    pub modifiers: ModifiersState,
    /// Start instant for animations.
    pub started: Instant,
    /// Last known window size in physical pixels.
    pub size: (u32, u32),
    /// Last smoke paint report when running smoke mode.
    pub last_smoke: Option<SmokeReport>,
}
