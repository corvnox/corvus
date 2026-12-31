// SPDX-License-Identifier: GPL-3.0-or-later

//! Runtime status of a pane's terminal session.

use std::fmt;

/// Presentation status for a terminal pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneStatus {
    /// No live session (e.g. restored SSH tab waiting for confirmation).
    Pending,
    /// Session is live and pumping output.
    Running,
    /// Child process exited with optional status code.
    Exited(Option<i32>),
    /// Session was detached to the session daemon.
    Detached,
}

impl PaneStatus {
    /// Short label for sidebar badges and tab tooltips.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Exited(_) => "exited",
            Self::Detached => "detached",
        }
    }

    /// Whether the status represents a live terminal.
    #[must_use]
    pub const fn is_live(self) -> bool {
        matches!(self, Self::Running)
    }
}

impl fmt::Display for PaneStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}
