// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab and pane lifecycle: open folders/profiles/SSH, split and close.

mod close;
mod connect;
mod destination;
mod exited;
mod open;
mod profile;
mod ssh;

pub(crate) use profile::spec_for_profile;
