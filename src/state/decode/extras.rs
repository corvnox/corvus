// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded decoding of recent actions, window position and default layout.

use super::super::error::StateError;

pub(super) fn decode_recent(raw: Vec<String>) -> Vec<String> {
    raw.into_iter()
        .filter(|item| !item.is_empty() && item.len() <= 128 && !item.chars().any(char::is_control))
        .take(24)
        .collect()
}

pub(super) fn decode_window_pos(
    x: Option<i32>,
    y: Option<i32>,
) -> Result<Option<(i32, i32)>, StateError> {
    match (x, y) {
        (None, None) => Ok(None),
        (Some(x), Some(y))
            if (-16_384..=16_384).contains(&x) && (-16_384..=16_384).contains(&y) =>
        {
            Ok(Some((x, y)))
        }
        _ => Err(StateError::Invalid(
            "invalid persisted window position".into(),
        )),
    }
}

pub(super) fn decode_default_layout(raw: Option<String>) -> Option<String> {
    let value = raw?;
    let (workspace, name) = value.split_once(':')?;
    if workspace.parse::<u32>().is_err()
        || name.trim().is_empty()
        || name.chars().count() > 64
        || name.chars().any(char::is_control)
    {
        return None;
    }
    Some(value)
}
