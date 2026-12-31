// SPDX-License-Identifier: GPL-3.0-or-later

//! Setting SSH form fields from user text.

use super::super::state::SshEditState;
use super::parse::{non_empty, parse_bool, parse_forwardings};

/// Sets an SSH form field from user text, returning a sanitized error on bad input.
pub fn ssh_set_field(edit: &mut SshEditState, index: usize, value: &str) -> Result<(), String> {
    let text = value.trim();
    let doc = &mut edit.doc;
    match index {
        0 => edit.name = text.to_owned(),
        1 => doc.host = text.to_owned(),
        2 => doc.user = non_empty(text),
        3 => {
            doc.port = if text.is_empty() {
                None
            } else {
                Some(
                    text.parse::<u16>()
                        .map_err(|_| "puerto invalido".to_owned())?,
                )
            };
        }
        4 => doc.identity_file = non_empty(text),
        5 => doc.jump_host = non_empty(text),
        6 => doc.cwd = non_empty(text),
        7 => doc.title = non_empty(text),
        8 => doc.color = non_empty(text),
        9 => {
            doc.tags = text
                .split(',')
                .map(str::trim)
                .filter(|tag| !tag.is_empty())
                .map(str::to_owned)
                .collect();
        }
        10 => doc.use_agent = parse_bool(text, doc.use_agent)?,
        11 => doc.request_tty = parse_bool(text, doc.request_tty)?,
        12 => doc.forwardings = parse_forwardings(text)?,
        _ => return Err("campo desconocido".into()),
    }
    Ok(())
}
