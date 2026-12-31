// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH edit form field labels and textual value extraction.

use super::super::state::SshEditState;
use crate::i18n::{Language, keys, text};

fn field_keys() -> [&'static str; 13] {
    [
        keys::ssh::SSH_FIELD_NAME,
        keys::ssh::SSH_FIELD_HOST,
        keys::ssh::SSH_FIELD_USER,
        keys::ssh::SSH_FIELD_PORT,
        keys::ssh::SSH_FIELD_IDENTITY,
        keys::ssh::SSH_FIELD_JUMP,
        keys::ssh::SSH_FIELD_CWD,
        keys::ssh::SSH_FIELD_TITLE,
        keys::ssh::SSH_FIELD_COLOR,
        keys::ssh::SSH_FIELD_TAGS,
        keys::ssh::SSH_FIELD_AGENT,
        keys::ssh::SSH_FIELD_TTY,
        keys::ssh::SSH_FIELD_FORWARDINGS,
    ]
}

/// Localized labels for the 13 SSH form fields.
#[must_use]
pub fn ssh_field_labels(lang: Language) -> [&'static str; 13] {
    let mut labels = [""; 13];
    for (slot, key) in labels.iter_mut().zip(field_keys()) {
        *slot = text(lang, key);
    }
    labels
}

/// Current textual value of an SSH form field.
#[must_use]
pub fn ssh_field_value(edit: &SshEditState, index: usize) -> String {
    let doc = &edit.doc;
    let opt = |value: &Option<String>| value.clone().unwrap_or_default();
    match index {
        0 => edit.name.clone(),
        1 => doc.host.clone(),
        2 => opt(&doc.user),
        3 => doc.port.map(|port| port.to_string()).unwrap_or_default(),
        4 => opt(&doc.identity_file),
        5 => opt(&doc.jump_host),
        6 => opt(&doc.cwd),
        7 => opt(&doc.title),
        8 => opt(&doc.color),
        9 => doc.tags.join(","),
        10 => bool_text(doc.use_agent),
        11 => bool_text(doc.request_tty),
        12 => doc
            .forwardings
            .iter()
            .map(|f| {
                let mut line = format!("{} {}", f.kind, f.bind);
                if let Some(target) = &f.target {
                    line.push(' ');
                    line.push_str(target);
                }
                line
            })
            .collect::<Vec<_>>()
            .join("; "),
        _ => String::new(),
    }
}

fn bool_text(value: bool) -> String {
    if value { "si".into() } else { "no".into() }
}
