// SPDX-License-Identifier: GPL-3.0-or-later

//! Separate Corvus state persistence (XDG state, atomic 0600, no secrets).

mod decode;
mod encode;
mod error;
mod model;
mod store;

pub use decode::{RestoredState, decode};
pub use encode::{snapshot, snapshot_with_window};
pub use error::StateError;
pub use model::{
    PersistedAxis, PersistedKind, PersistedNode, PersistedPane, PersistedState, PersistedTab,
    PersistedWorkspace, STATE_VERSION,
};
pub use store::{MAX_STATE_BYTES, load, save};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_multi;
