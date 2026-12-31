// SPDX-License-Identifier: GPL-3.0-or-later

//! Validation and decoding of untrusted persisted state into models.

mod model;
mod node;
mod root;
mod tab;

pub use model::RestoredState;
pub use root::decode;
