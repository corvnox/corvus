// SPDX-License-Identifier: GPL-3.0-or-later

//! Stable translation keys grouped by responsibility.
#![allow(missing_docs)]

pub mod a11y;
pub mod all;
pub mod chrome;
pub mod common;
pub mod context;
pub mod files;
pub mod layout;
pub mod manager;
pub mod messages;
mod missing;
pub mod modal;
pub mod notice;
pub mod palette;
pub mod settings;
pub mod ssh;
pub mod text;
pub mod theme_panel;

pub use all::{ALL, iter};
pub use missing::MISSING;
