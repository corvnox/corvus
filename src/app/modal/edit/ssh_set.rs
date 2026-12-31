// SPDX-License-Identifier: GPL-3.0-or-later

//! Setting SSH form fields from user text.

use crate::i18n::{Language, keys, text};

use super::super::state::SshEditState;
use super::parse::{non_empty, parse_bool, parse_forwardings};

/// Sets an SSH form field from user text, returning a sanitized error on bad input.
pub fn ssh_set_field(
    edit: &mut SshEditState,
    index: usize,
    value: &str,
    lang: Language,
) -> Result<(), String> {
    let text_value = value.trim();
    let doc = &mut edit.doc;
    match index {
        0 => edit.name = text_value.to_owned(),
        1 => doc.host = text_value.to_owned(),
        2 => doc.user = non_empty(text_value),
        3 => {
            doc.port = if text_value.is_empty() {
                None
            } else {
                Some(
                    text_value
                        .parse::<u16>()
                        .map_err(|_| text(lang, keys::messages::ERROR_PORT).to_owned())?,
                )
            };
        }
        4 => doc.identity_file = non_empty(text_value),
        5 => doc.jump_host = non_empty(text_value),
        6 => doc.cwd = non_empty(text_value),
        7 => doc.title = non_empty(text_value),
        8 => doc.color = non_empty(text_value),
        9 => {
            doc.tags = text_value
                .split(',')
                .map(str::trim)
                .filter(|tag| !tag.is_empty())
                .map(str::to_owned)
                .collect();
        }
        10 => doc.use_agent = parse_bool(text_value, doc.use_agent, lang)?,
        11 => doc.request_tty = parse_bool(text_value, doc.request_tty, lang)?,
        12 => doc.forwardings = parse_forwardings(text_value, lang)?,
        _ => return Err(text(lang, keys::messages::ERROR_UNKNOWN_FIELD).to_owned()),
    }
    Ok(())
}
