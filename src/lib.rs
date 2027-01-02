// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus terminal session manager app for Corvnox Terminal.
//!
//! Corvus launches and manages Corvnox terminal sessions (local folders,
//! profiles and SSH) with a sidebar, Corvnox-controlled top tabs and free split
//! panes. Configuration and persisted state are separate validated files.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod app;
pub mod cli;
pub mod config;
pub mod error;
pub mod files;
pub mod geometry;
pub mod host;
pub mod i18n;
pub mod model;
pub mod platform;
pub mod ssh;
pub mod state;
pub mod terminal;
pub mod theme;
pub mod ui;

pub use app::{AppOptions, CorvusApp};
pub use error::CorvusError;
pub use host::run;
