// SPDX-License-Identifier: GPL-3.0-or-later

//! Editable SSH profile TOML document structs.

use serde::{Deserialize, Serialize};

/// One forwarding entry inside a profile document.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForwardingDocument {
    /// `local`, `remote` or `dynamic`.
    pub kind: String,
    /// Bind endpoint `host:port`.
    pub bind: String,
    /// Optional target endpoint `host:port`.
    #[serde(default)]
    pub target: Option<String>,
}

/// Editable SSH profile TOML document (no secret fields exist).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ProfileDocument {
    /// Remote host.
    pub host: String,
    /// Optional user.
    pub user: Option<String>,
    /// Optional TCP port.
    pub port: Option<u16>,
    /// Optional identity file path.
    pub identity_file: Option<String>,
    /// Enable agent forwarding.
    pub use_agent: bool,
    /// Optional proxy jump.
    pub jump_host: Option<String>,
    /// TCP forwardings.
    pub forwardings: Vec<ForwardingDocument>,
    /// Optional local working directory.
    pub cwd: Option<String>,
    /// Optional display title.
    pub title: Option<String>,
    /// Optional display color token.
    pub color: Option<String>,
    /// Optional classification tags.
    pub tags: Vec<String>,
    /// Optional known hosts override.
    pub user_known_hosts_file: Option<String>,
    /// Optional global known hosts override.
    pub global_known_hosts_file: Option<String>,
    /// Request a remote TTY.
    pub request_tty: bool,
}
