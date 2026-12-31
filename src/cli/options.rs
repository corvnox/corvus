// SPDX-License-Identifier: GPL-3.0-or-later

//! Parsed command-line option container.

use std::path::PathBuf;

/// Parsed command-line options.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CliOptions {
    /// Render real painted frames, verify paint coverage and exit.
    pub smoke: bool,
    /// Explicit configuration file path.
    pub config: Option<PathBuf>,
    /// Explicit persisted state file path.
    pub state: Option<PathBuf>,
    /// Optional local folder to open as a new tab at startup.
    pub open_dir: Option<PathBuf>,
    /// Print help and exit.
    pub help: bool,
    /// Print version and exit.
    pub version: bool,
}
