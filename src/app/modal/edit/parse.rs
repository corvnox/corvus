// SPDX-License-Identifier: GPL-3.0-or-later

//! Parsing helpers for SSH form field values.

use crate::i18n::{Language, keys, text};
use crate::ssh::ForwardingDocument;

pub(super) fn non_empty(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_owned())
}

pub(super) fn parse_bool(text: &str, current: bool, lang: Language) -> Result<bool, String> {
    match text.to_ascii_lowercase().as_str() {
        "si" | "sí" | "true" | "1" | "yes" => Ok(true),
        "no" | "false" | "0" => Ok(false),
        "" => Ok(current),
        _ => Err(text_for(lang, keys::messages::ERROR_BOOL)),
    }
}

pub(super) fn parse_forwardings(
    text: &str,
    lang: Language,
) -> Result<Vec<ForwardingDocument>, String> {
    let mut out = Vec::new();
    if text.is_empty() {
        return Ok(out);
    }
    for entry in text.split(';') {
        let tokens: Vec<&str> = entry.split_whitespace().collect();
        if tokens.len() < 2 {
            return Err(text_for(lang, keys::messages::ERROR_FORWARDING));
        }
        let kind = match tokens[0] {
            "local" => "local",
            "remote" => "remote",
            "dynamic" => "dynamic",
            _ => return Err(text_for(lang, keys::messages::ERROR_FORWARDING_KIND)),
        };
        let target = tokens.get(2).map(|value| (*value).to_owned());
        out.push(ForwardingDocument {
            kind: kind.to_owned(),
            bind: tokens[1].to_owned(),
            target,
        });
    }
    Ok(out)
}

fn text_for(lang: Language, key: &str) -> String {
    text(lang, key).to_owned()
}
