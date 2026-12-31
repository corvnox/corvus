// SPDX-License-Identifier: GPL-3.0-or-later

//! Snapshot conversion from live workspace hierarchy into persisted DTOs.

mod node;
mod snapshot;
mod tab;

pub use snapshot::{snapshot, snapshot_full, snapshot_with_window, snapshot_workspace};
