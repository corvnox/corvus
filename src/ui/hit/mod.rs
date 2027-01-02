// SPDX-License-Identifier: GPL-3.0-or-later

//! Hit-test map populated during painting for mouse routing.

mod map;
mod queries;
mod types;

pub use map::HitMap;
pub use types::{DividerHit, ModalHit, TabHit, WorkspaceHit};
