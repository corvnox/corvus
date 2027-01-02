// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme config schema with optional token overrides.

mod ansi;
mod default;
mod methods;
mod model;
pub(crate) mod tokens;

pub use model::ThemeConfig;
pub use tokens::{TOKEN_NAMES, set_token, token_value};
