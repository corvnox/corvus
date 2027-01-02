// SPDX-License-Identifier: GPL-3.0-or-later

//! Validation and decoding of untrusted persisted state into models.

mod extras;
mod layout;
mod layouts;
mod model;
mod node;
mod root;
mod sidebar;
mod tab;
mod window;
mod workspace;

pub use layout::decode_layout_tabs;
pub use model::RestoredState;
pub use root::decode;
