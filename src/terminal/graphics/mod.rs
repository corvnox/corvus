// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-pane graphics pipeline: kernel graphics events to image store and
//! renderer image layers.

mod layers;
mod store;

#[cfg(test)]
mod tests;

pub(crate) use layers::image_layers;
pub(crate) use store::{handle_kernel_event, new_store};
