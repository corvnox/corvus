// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu target kinds for right-click actions.

use std::path::PathBuf;

use crate::model::ids::{PaneId, TabId, WorkspaceId};

/// Element kind that received a contextual right click.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContextTarget {
    /// Folder favorite or recent entry.
    Folder {
        /// Absolute folder path.
        path: PathBuf,
        /// Favorite list index when present.
        favorite_index: Option<usize>,
        /// Recent list index when present.
        recent_index: Option<usize>,
    },
    /// Saved SSH connection profile.
    Ssh {
        /// Profile name.
        name: String,
    },
    /// Local shell profile.
    Profile {
        /// Profile list index.
        index: usize,
        /// Profile display name.
        name: String,
    },
    /// Open terminal session (pane).
    Session {
        /// Owning tab.
        tab: TabId,
        /// Pane id.
        pane: PaneId,
    },
    /// Top workspace bar entry.
    Workspace {
        /// Workspace id.
        workspace: WorkspaceId,
    },
    /// Terminal tab strip entry.
    Tab {
        /// Tab id.
        tab: TabId,
    },
}
