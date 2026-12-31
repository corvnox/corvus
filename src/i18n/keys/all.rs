// SPDX-License-Identifier: GPL-3.0-or-later

//! Key lists grouped by responsibility for parity tests.

use super::{a11y, chrome, common, context, layout, messages, modal, notice, ssh};

/// Every key group that must exist in all catalogs.
pub const ALL: &[&[&str]] = &[
    common::ALL,
    chrome::ALL,
    context::ALL,
    modal::ALL,
    ssh::ALL,
    layout::ALL,
    messages::ALL,
    notice::ALL,
    a11y::ALL,
];

/// Iterates every declared key.
pub fn iter() -> impl Iterator<Item = &'static str> {
    ALL.iter().flat_map(|group| group.iter().copied())
}
