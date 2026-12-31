// SPDX-License-Identifier: GPL-3.0-or-later

//! Persisted state DTOs (separate from configuration; no secrets).

mod state;
mod tab;

pub use state::{PersistedState, STATE_VERSION};
pub use tab::{PersistedAxis, PersistedKind, PersistedNode, PersistedPane, PersistedTab};
