// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening configured local shell profiles as tabs or splits.

use crate::i18n::keys;
use crate::model::pane::{PaneSpec, SessionKind};
use crate::model::profile::ShellProfile;
use crate::model::split::Axis;

use super::super::state::CorvusApp;

impl CorvusApp {
    /// Opens a configured local shell profile as tab or split.
    pub fn open_profile(&mut self, index: usize, split: Option<Axis>) -> bool {
        let Some(profile) = self.profiles.get(index).cloned() else {
            self.notice = Some(self.tr(keys::notice::NOTICE_PROFILE_NOT_FOUND).to_owned());
            return false;
        };
        let spec = spec_for_profile(&profile);
        match split {
            Some(axis) => self.split_active(axis, spec).is_some(),
            None => self.open_spec_tab(spec, &profile.name, None).is_some(),
        }
    }
}

/// Builds a local spec from a configured shell profile.
#[must_use]
pub fn spec_for_profile(profile: &ShellProfile) -> PaneSpec {
    PaneSpec {
        kind: SessionKind::Local,
        cwd: profile.cwd.clone(),
        ssh_profile: None,
        shell_profile: Some(profile.name.clone()),
        program: Some(profile.program.clone()),
        args: profile.args.clone(),
    }
}
