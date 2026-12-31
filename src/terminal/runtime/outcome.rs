// SPDX-License-Identifier: GPL-3.0-or-later

//! Events collected during one bounded pump pass.

/// Events collected during one bounded pump pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PumpOutcome {
    /// Whether visible terminal state changed.
    pub dirty: bool,
    /// Whether a bell or notification requested attention.
    pub attention: bool,
    /// Sanitized terminal title update.
    pub title: Option<String>,
    /// Sanitized cwd update.
    pub cwd: Option<String>,
    /// Progress state/percent update.
    pub progress: Option<(u8, Option<u8>)>,
    /// Child exit status when the process ended.
    pub exit: Option<Option<i32>>,
}
