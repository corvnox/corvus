// SPDX-License-Identifier: GPL-3.0-or-later

//! Loading SSH profiles into a safe display collection.

use corvnox_ssh::load_profiles_from;

use crate::config::SshConfig;

use super::super::collection::SshCollection;
use super::super::helper::{detect_helper, helper_name};
use super::super::views::SshProfileView;
use super::model::SshStore;

impl SshStore {
    /// Loads profiles with helper status; missing directory is empty.
    #[must_use]
    pub fn collection(&self, config: &SshConfig) -> SshCollection {
        let helper = detect_helper(helper_name(config)).map(|path| path.display().to_string());
        if !self.dir.exists() {
            return SshCollection {
                profiles: Vec::new(),
                diagnostics: Vec::new(),
                helper,
            };
        }
        match load_profiles_from(&self.dir) {
            Ok(profiles) => SshCollection {
                profiles: profiles.iter().map(SshProfileView::from_profile).collect(),
                diagnostics: profiles.errors().iter().map(ToString::to_string).collect(),
                helper,
            },
            Err(error) => SshCollection {
                profiles: Vec::new(),
                diagnostics: vec![error.to_string()],
                helper,
            },
        }
    }
}
