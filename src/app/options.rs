// SPDX-License-Identifier: GPL-3.0-or-later

//! Startup options for the Corvus app.

use std::path::PathBuf;

/// Startup options forwarded from the command line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppOptions {
    /// Render real painted frames, verify coverage and exit.
    pub smoke: bool,
    /// Explicit config file path.
    pub config: Option<PathBuf>,
    /// Explicit state file path.
    pub state: Option<PathBuf>,
    /// Local folder to open as a new tab at startup.
    pub open_dir: Option<PathBuf>,
}
