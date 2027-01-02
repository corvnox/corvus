// SPDX-License-Identifier: GPL-3.0-or-later

//! Snapshot conversion from live workspace hierarchy into persisted DTOs.

mod node;
mod parts;
mod snapshot;
mod snapshot_tab;
mod tab;

pub use snapshot::{
    snapshot, snapshot_complete, snapshot_full, snapshot_with_window, snapshot_workspace,
};
pub use snapshot_tab::snapshot_tab;
