// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH profile management, strict invocation preview and helper fallback.

mod collection;
mod connect;
mod document;
mod error;
mod helper;
mod store;
mod views;

pub use collection::SshCollection;
pub use connect::{SshConnect, preview, preview_line};
pub use document::{ForwardingDocument, ProfileDocument};
pub use error::SshError;
pub use helper::{DEFAULT_HELPER, detect_helper, helper_name, ssh_visible};
pub use store::{MAX_PROFILE_BYTES, MAX_PROFILE_NAME, SshStore, validate_name};
pub use views::SshProfileView;

#[cfg(test)]
mod tests;
