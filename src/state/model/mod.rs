// SPDX-License-Identifier: GPL-3.0-or-later

//! Persisted state DTO exports.

mod state;
mod tab;
mod workspace;

pub use state::{PersistedState, STATE_VERSION};
pub use tab::{PersistedAxis, PersistedKind, PersistedNode, PersistedPane, PersistedTab};
pub use workspace::PersistedWorkspace;
