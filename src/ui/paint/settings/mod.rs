// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings panel overlay painting: frame, header, filter, rows and footer.

mod footer;
mod frame;
mod header;
mod layout;
mod rows;
mod tabs;

pub(crate) use frame::paint;
