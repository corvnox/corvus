// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome drag/drop model, target computation and drop application.

mod apply;
mod model;
mod target;
mod targets;

pub use model::{ChromeDragState, DragSource, DropTarget, DropZone, PendingClick};
pub use target::update_drag;

pub(crate) use apply::apply_drop;
