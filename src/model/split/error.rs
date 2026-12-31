// SPDX-License-Identifier: GPL-3.0-or-later

//! Errors produced by free split tree operations.

use std::fmt;

/// Failure while splitting, closing or validating a split tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitError {
    /// Target pane is not part of the tree.
    PaneNotFound,
    /// Cannot remove the last remaining pane.
    LastPane,
    /// Split identifier was not found.
    SplitNotFound,
    /// Operation would exceed the configured pane limit.
    PaneLimit,
    /// Tree exceeds depth or leaf bounds.
    TooDeep,
}

impl fmt::Display for SplitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::PaneNotFound => "pane not found in split tree",
            Self::LastPane => "cannot close the last pane",
            Self::SplitNotFound => "split not found",
            Self::PaneLimit => "pane limit reached",
            Self::TooDeep => "split tree exceeds bounds",
        })
    }
}

impl std::error::Error for SplitError {}
