// SPDX-License-Identifier: GPL-3.0-or-later

//! Detached sessions overlay state.

use corvnox_session::ipc::payload::PaneInfo;

/// Open detached sessions panel state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetachedState {
    /// Session state directory root used to reach the daemon.
    pub root: std::path::PathBuf,
    /// Daemon pane metadata list.
    pub sessions: Vec<PaneInfo>,
    /// Selected session index.
    pub selected: usize,
}
