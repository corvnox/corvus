// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane runtime struct and constructors.

use std::path::PathBuf;

use corvnox_graphics::GraphicsStore;
use corvnox_render::Surface;
use window::session_bridge::SessionBridge;

use crate::model::pane::PaneStatus;

/// Runtime state for one terminal pane.
pub struct PaneRuntime {
    /// Live direct-mode session when attached.
    pub session: Option<SessionBridge>,
    /// Current presentation status.
    pub status: PaneStatus,
    /// Current grid columns.
    pub cols: u16,
    /// Current grid rows.
    pub rows: u16,
    /// Cached rendered terminal surface.
    pub surface: Option<Surface>,
    /// Whether the surface must be re-rendered.
    pub surface_dirty: bool,
    /// Last cwd reported by the shell or spec.
    pub cwd: Option<PathBuf>,
    /// Last sanitized terminal title.
    pub terminal_title: Option<String>,
    /// Scrollback viewport offset.
    pub scroll_offset: usize,
    /// Bounded image/graphics store for this pane.
    pub(crate) graphics: GraphicsStore,
    /// Cell width used for graphics placement (physical pixels).
    pub(crate) cell_width: u32,
    /// Cell height used for graphics placement (physical pixels).
    pub(crate) cell_height: u32,
}

impl PaneRuntime {
    /// Creates runtime around a live session.
    #[must_use]
    pub fn live(session: SessionBridge, cols: u16, rows: u16, cwd: Option<PathBuf>) -> Self {
        Self {
            session: Some(session),
            status: PaneStatus::Running,
            cols,
            rows,
            surface: None,
            surface_dirty: true,
            cwd,
            terminal_title: None,
            scroll_offset: 0,
            graphics: super::super::graphics::new_store(),
            cell_width: 8,
            cell_height: 16,
        }
    }

    /// Creates a pending runtime for restored SSH panes (no auto-connect).
    #[must_use]
    pub fn pending() -> Self {
        Self {
            session: None,
            status: PaneStatus::Pending,
            cols: 1,
            rows: 1,
            surface: None,
            surface_dirty: true,
            cwd: None,
            terminal_title: None,
            scroll_offset: 0,
            graphics: super::super::graphics::new_store(),
            cell_width: 8,
            cell_height: 16,
        }
    }
}
