// SPDX-License-Identifier: GPL-3.0-or-later

//! Resolving theme presets overlaid with config overrides.

mod accessors;
mod builder;
mod model;

pub use builder::effective_preset;
pub use model::ResolvedTheme;
