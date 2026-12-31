// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded SSH profile directory store: load, save, duplicate and delete.

mod collection;
mod model;
mod read;
mod write;

pub use model::{MAX_PROFILE_BYTES, MAX_PROFILE_NAME, SshStore, validate_name};
