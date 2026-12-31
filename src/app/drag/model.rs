// SPDX-License-Identifier: GPL-3.0-or-later

//! Drag sources, drop targets and pending click state.

use std::path::PathBuf;

use crate::model::ids::{PaneId, TabId, WorkspaceId};
use crate::model::sidebar::SidebarItem;

/// Item being dragged from chrome or the sidebar.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum DragSource {
    Workspace(WorkspaceId),
    Tab { workspace: WorkspaceId, tab: TabId },
    Folder(PathBuf),
    Ssh(String),
    Profile(usize),
}

/// Pane drop zone edge or center.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum DropZone {
    Center,
    Left,
    Right,
    Top,
    Bottom,
}

/// Computed drop target under the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum DropTarget {
    WorkspaceSlot {
        workspace: WorkspaceId,
        index: usize,
    },
    TabSlot {
        workspace: WorkspaceId,
        index: usize,
    },
    Sidebar {
        workspace: WorkspaceId,
    },
    Pane {
        tab: TabId,
        pane: PaneId,
        zone: DropZone,
    },
}

/// Active or pending chrome drag gesture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChromeDragState {
    /// Drag payload.
    pub source: DragSource,
    /// Pointer start position in physical pixels.
    pub start: (i32, i32),
    /// Whether movement passed the drag threshold.
    pub active: bool,
    /// Current computed drop target.
    pub target: Option<DropTarget>,
}

impl ChromeDragState {
    /// Creates a new pending drag candidate.
    #[must_use]
    pub fn new(source: DragSource, start: (i32, i32)) -> Self {
        Self {
            source,
            start,
            active: false,
            target: None,
        }
    }
}

/// Click action deferred until release when no drag occurred.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum PendingClick {
    Workspace(WorkspaceId),
    Tab(TabId),
    Sidebar(SidebarItem),
}
