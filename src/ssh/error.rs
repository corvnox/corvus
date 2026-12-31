// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH module errors.

use std::fmt;

/// Error produced by SSH profile storage, validation or connect preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SshError {
    /// Invalid profile name or field value.
    Invalid(String),
    /// Requested profile was not found.
    NotFound(String),
    /// File I/O failure while reading or writing profiles.
    Io(String),
    /// Helper or system ssh executable is unavailable.
    HelperUnavailable(String),
}

impl fmt::Display for SshError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(message) => write!(formatter, "invalid ssh profile: {message}"),
            Self::NotFound(name) => write!(formatter, "ssh profile not found: {name}"),
            Self::Io(message) => write!(formatter, "ssh profile I/O error: {message}"),
            Self::HelperUnavailable(message) => {
                write!(formatter, "ssh helper unavailable: {message}")
            }
        }
    }
}

impl std::error::Error for SshError {}
