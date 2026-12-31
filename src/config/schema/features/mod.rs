// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH, cursor, motion and local profile feature schemas.

mod cursor;
mod motion;
mod profile;
mod shortcuts;
mod ssh;

pub use cursor::{CursorConfig, CursorShape, CursorStyle};
pub use motion::MotionConfig;
pub use profile::ProfileConfig;
pub use shortcuts::ShortcutsConfig;
pub use ssh::SshConfig;
