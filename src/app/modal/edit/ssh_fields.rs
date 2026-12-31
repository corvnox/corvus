// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH edit form field labels and textual value extraction.

use super::super::state::SshEditState;

const SSH_FIELDS: [&str; 13] = [
    "Nombre",
    "Host",
    "Usuario",
    "Puerto",
    "Identity file",
    "Jump host",
    "CWD local",
    "Titulo",
    "Color",
    "Tags",
    "Usar agente",
    "Pedir TTY",
    "Forwardings",
];

/// Labels for the 13 SSH form fields.
#[must_use]
pub fn ssh_field_labels() -> [&'static str; 13] {
    SSH_FIELDS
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
