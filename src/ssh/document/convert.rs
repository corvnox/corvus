// SPDX-License-Identifier: GPL-3.0-or-later

//! Conversions between ProfileDocument and corvnox-ssh Profile.

use corvnox_ssh::{ForwardKind, Forwarding, Profile};

use super::model::{ForwardingDocument, ProfileDocument};

impl ProfileDocument {
    /// Captures a loaded profile for editing.
    #[must_use]
    pub fn from_profile(profile: &Profile) -> Self {
        Self {
            host: profile.host.clone(),
            user: profile.user.clone(),
            port: profile.port,
            identity_file: profile.identity_file.clone(),
            use_agent: profile.use_agent,
            jump_host: profile.jump_host.clone(),
            forwardings: profile.forwardings.iter().map(forwarding_to_doc).collect(),
            cwd: profile.cwd.clone(),
            title: profile.title.clone(),
            color: profile.color.clone(),
            tags: profile.tags.clone(),
            user_known_hosts_file: profile.user_known_hosts_file.clone(),
            global_known_hosts_file: profile.global_known_hosts_file.clone(),
            request_tty: profile.request_tty,
        }
    }

    /// Converts this document into a `corvnox-ssh` profile.
    #[must_use]
    pub fn to_profile(&self, name: &str) -> Profile {
        Profile {
            name: name.to_owned(),
            host: self.host.clone(),
            user: self.user.clone(),
            port: self.port,
            identity_file: self.identity_file.clone(),
            use_agent: self.use_agent,
            jump_host: self.jump_host.clone(),
            forwardings: self.forwardings.iter().map(forwarding_from_doc).collect(),
            cwd: self.cwd.clone(),
            title: self.title.clone(),
            color: self.color.clone(),
            tags: self.tags.clone(),
            user_known_hosts_file: self.user_known_hosts_file.clone(),
            global_known_hosts_file: self.global_known_hosts_file.clone(),
            request_tty: self.request_tty,
        }
    }
}

fn forwarding_to_doc(forwarding: &Forwarding) -> ForwardingDocument {
    ForwardingDocument {
        kind: match forwarding.kind {
            ForwardKind::Local => "local",
            ForwardKind::Remote => "remote",
            ForwardKind::Dynamic => "dynamic",
        }
        .to_owned(),
        bind: forwarding.bind.clone(),
        target: forwarding.target.clone(),
    }
}

fn forwarding_from_doc(doc: &ForwardingDocument) -> Forwarding {
    let kind = match doc.kind.as_str() {
        "remote" => ForwardKind::Remote,
        "dynamic" => ForwardKind::Dynamic,
        _ => ForwardKind::Local,
    };
    Forwarding {
        kind,
        bind: doc.bind.clone(),
        target: doc.target.clone(),
    }
}
