// SPDX-License-Identifier: GPL-3.0-or-later

//! Fuzzy command palette and quick-open across Corvus state.

mod command_entries;
mod entries;
mod execute;
mod launcher_entries;
mod quick_entries;
mod quick_files;
mod quick_places;
mod quick_sections;
mod ranking;
mod recent;
mod state;
mod status;

pub use entries::PaletteEntry;
pub use state::{PaletteKind, PaletteState};
