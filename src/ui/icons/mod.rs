// SPDX-License-Identifier: GPL-3.0-or-later

//! Vector icon set for Corvus chrome (14-16 logical px, 1.4-1.6 px stroke).

mod chrome;
mod extra;
mod kinds;
mod places;
mod status;

pub(crate) use chrome::{chevron, close, collapse, minus, plus, search};
pub(crate) use extra::{file, info, menu, settings, split};
pub(crate) use kinds::{terminal_local, terminal_ssh, workspace};
pub(crate) use places::{folder, profile};
pub(crate) use status::{attention, pin, progress, status_shape};
