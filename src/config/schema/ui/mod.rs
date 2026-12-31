// SPDX-License-Identifier: GPL-3.0-or-later

//! UI chrome, font, layout and restore config schemas.

mod chrome;
mod density;
mod font;
mod layout;

pub use chrome::UiConfig;
pub use density::Density;
pub use font::FontConfig;
pub use layout::{LayoutConfig, RestoreConfig};
