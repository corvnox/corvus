// SPDX-License-Identifier: GPL-3.0-or-later

//! Validating persisted window logical dimensions.

use super::super::error::StateError;

/// Validates optional persisted window width/height.
pub(super) fn decode_window(
    width: Option<u32>,
    height: Option<u32>,
) -> Result<Option<(u32, u32)>, StateError> {
    match (width, height) {
        (None, None) => Ok(None),
        (Some(w), Some(h)) if (640..=7680).contains(&w) && (420..=4320).contains(&h) => {
            Ok(Some((w, h)))
        }
        _ => Err(StateError::Invalid("invalid window size".into())),
    }
}
