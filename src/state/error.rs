// SPDX-License-Identifier: GPL-3.0-or-later

//! Error type for Corvus persisted state.

use std::fmt;

/// Persisted state failure (I/O, size, parse or validation).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StateError {
    /// File I/O failure.
    Io(String),
    /// File exceeds the documented size bound.
    TooLarge,
    /// Malformed or invalid state data.
    Invalid(String),
}

impl fmt::Display for StateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(message) => write!(formatter, "state I/O error: {message}"),
            Self::TooLarge => formatter.write_str("state file exceeds size limit"),
            Self::Invalid(message) => write!(formatter, "invalid state: {message}"),
        }
    }
}

impl std::error::Error for StateError {}
