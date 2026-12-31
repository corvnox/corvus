// SPDX-License-Identifier: GPL-3.0-or-later

//! Safe SSH profile display views and collection snapshots.

use corvnox_ssh::Profile;

use crate::model::sanitize::{sanitize_or, sanitize_text};

/// Maximum sanitized display label characters.
const MAX_LABEL_CHARS: usize = 64;

/// Safe display view of one SSH profile (no secret material exists).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshProfileView {
    /// Profile file stem name.
    pub name: String,
    /// Remote host.
    pub host: String,
    /// Optional remote user.
    pub user: Option<String>,
    /// Optional TCP port.
    pub port: Option<u16>,
    /// Optional display title.
    pub title: Option<String>,
    /// Optional `#rrggbb` display color.
    pub color: Option<String>,
    /// Optional classification tags.
    pub tags: Vec<String>,
}

impl SshProfileView {
    /// Builds a sanitized view from a loaded profile.
    #[must_use]
    pub fn from_profile(profile: &Profile) -> Self {
        Self {
            name: sanitize_or(&profile.name, MAX_LABEL_CHARS, "profile"),
            host: sanitize_or(&profile.host, MAX_LABEL_CHARS, "host"),
            user: profile
                .user
                .as_deref()
                .and_then(|raw| sanitize_text(raw, MAX_LABEL_CHARS)),
            port: profile.port,
            title: profile
                .title
                .as_deref()
                .and_then(|raw| sanitize_text(raw, MAX_LABEL_CHARS)),
            color: crate::model::tab::sanitize_accent(profile.color.clone()),
            tags: profile
                .tags
                .iter()
                .take(8)
                .filter_map(|tag| sanitize_text(tag, 24))
                .collect(),
        }
    }

    /// One-line destination summary for sidebar rows.
    #[must_use]
    pub fn destination(&self) -> String {
        let user = self.user.as_deref().unwrap_or("");
        match (user.is_empty(), self.port) {
            (true, None) => self.host.clone(),
            (true, Some(port)) => format!("{}:{port}", self.host),
            (false, None) => format!("{user}@{}", self.host),
            (false, Some(port)) => format!("{user}@{}:{port}", self.host),
        }
    }

    /// Sidebar label (`TITLE` or profile name).
    #[must_use]
    pub fn label(&self) -> &str {
        self.title.as_deref().unwrap_or(&self.name)
    }
}
