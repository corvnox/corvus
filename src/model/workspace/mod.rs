// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace model: workspaces, terminal tabs, free splits and pane specs.

mod model;
mod ops;
mod query;
mod space;
#[cfg(test)]
mod tests;

pub use model::{MAX_PANES, MAX_TABS, MAX_WORKSPACES, Workspace};
pub use space::{MAX_SPACE_TITLE_CHARS, Space};
