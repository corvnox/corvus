// SPDX-License-Identifier: GPL-3.0-or-later

//! Short terminal detail labels for sidebar rows.

use std::path::Path;

use crate::model::sanitize::sanitize_text;

const MAX_DETAIL_CHARS: usize = 48;

pub(super) fn short_path(path: &Path) -> String {
    let raw = path
        .file_name()
        .and_then(|name| name.to_str())
        .or_else(|| path.to_str())
        .unwrap_or("shell");
    sanitize_text(raw, MAX_DETAIL_CHARS).unwrap_or_else(|| String::from("shell"))
}
