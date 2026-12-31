// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level error type for the Corvus app.

use std::fmt;

/// Error produced by Corvus startup, config, state, SSH or terminal handling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CorvusError {
    /// Invalid command-line usage.
    Usage(String),
    /// Configuration load or validation failure.
    Config(String),
    /// Persisted state failure.
    State(String),
    /// SSH profile or helper failure.
    Ssh(String),
    /// Terminal/session failure.
    Session(String),
    /// Rendering or GPU failure.
    Render(String),
    /// Window/event-loop failure.
    Window(String),
}

impl fmt::Display for CorvusError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(formatter, "usage error: {message}"),
            Self::Config(message) => write!(formatter, "config error: {message}"),
            Self::State(message) => write!(formatter, "state error: {message}"),
            Self::Ssh(message) => write!(formatter, "ssh error: {message}"),
            Self::Session(message) => write!(formatter, "session error: {message}"),
            Self::Render(message) => write!(formatter, "render error: {message}"),
            Self::Window(message) => write!(formatter, "window error: {message}"),
        }
    }
}

impl std::error::Error for CorvusError {}
