// SPDX-License-Identifier: GPL-3.0-or-later

//! Loaded SSH profile collection snapshot.

use super::error::SshError;
use super::views::SshProfileView;

/// Loaded SSH profiles plus sanitized diagnostics and helper status.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SshCollection {
    /// Sorted valid profile views.
    pub profiles: Vec<SshProfileView>,
    /// Sanitized profile load diagnostics.
    pub diagnostics: Vec<String>,
    /// Resolved helper path/name when detected.
    pub helper: Option<String>,
}

impl SshCollection {
    /// Finds a profile view by name.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&SshProfileView> {
        self.profiles.iter().find(|profile| profile.name == name)
    }

    /// Returns the profile at index or a not-found error.
    pub fn get(&self, name: &str) -> Result<&SshProfileView, SshError> {
        self.find(name)
            .ok_or_else(|| SshError::NotFound(name.to_owned()))
    }
}
