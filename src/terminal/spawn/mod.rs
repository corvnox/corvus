// SPDX-License-Identifier: GPL-3.0-or-later

//! Spawns local shell, profile or strict SSH terminals through `SessionBridge`.

mod command;
mod model;

pub use model::{SpawnContext, spawn_for};
