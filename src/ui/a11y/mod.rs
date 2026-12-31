// SPDX-License-Identifier: GPL-3.0-or-later

//! Semantic accessibility model (roles, expanded/selected, accessible names).

mod build;
mod model;
mod nodes;

pub use build::build;
pub use model::{A11yNode, A11yRole, A11yTree};

#[cfg(test)]
mod tests;
