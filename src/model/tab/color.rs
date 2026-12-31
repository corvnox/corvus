// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab accent validation and pane kind hints.

use crate::model::pane::{PaneSpec, SessionKind};

/// Maximum accent color token bytes.
pub const MAX_ACCENT_BYTES: usize = 32;

/// Validates `#rrggbb` accent colors; anything else is dropped.
#[must_use]
pub fn sanitize_accent(accent: Option<String>) -> Option<String> {
    let value = accent?;
    let bytes = value.as_bytes();
    let valid = value.len() == 7
        && value.len() <= MAX_ACCENT_BYTES
        && bytes[0] == b'#'
        && bytes[1..].iter().all(u8::is_ascii_hexdigit);
    valid.then(|| value.to_ascii_lowercase())
}

/// Extracts a pane spec label used for kind icons.
#[must_use]
pub fn tab_kind_hint(spec: &PaneSpec) -> &'static str {
    match spec.kind {
        SessionKind::Ssh => "ssh",
        SessionKind::Local => "local",
    }
}
