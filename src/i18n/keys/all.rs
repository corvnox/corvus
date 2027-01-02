// SPDX-License-Identifier: GPL-3.0-or-later

//! Key lists grouped by responsibility for parity tests.

use super::{
    a11y, chrome, common, context, files, layout, manager, messages, modal, notice, palette,
    settings, ssh, text, theme_panel,
};

/// Every key group that must exist in all catalogs.
pub const ALL: &[&[&str]] = &[
    common::ALL,
    chrome::banner::ALL,
    chrome::palette::ALL,
    context::ALL,
    modal::ALL,
    ssh::ALL,
    layout::ALL,
    manager::ALL,
    messages::ALL,
    notice::ALL,
    a11y::ALL,
    palette::ALL,
    files::ALL,
    settings::labels::ALL,
    settings::meta::ALL,
    text::ALL,
    theme_panel::tokens::ALL,
    theme_panel::ansi::ALL,
    theme_panel::options::ALL,
];

/// Iterates every declared key.
pub fn iter() -> impl Iterator<Item = &'static str> {
    ALL.iter().flat_map(|group| group.iter().copied())
}
