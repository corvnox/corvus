// SPDX-License-Identifier: GPL-3.0-or-later

//! Reduced-motion behavior configuration.

use serde::{Deserialize, Serialize};

/// Reduced-motion behavior.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MotionConfig {
    /// Honor the reduced flag (steady cursor, no animation).
    pub respect_reduced_motion: bool,
    /// Explicit reduced-motion request.
    pub reduced: bool,
}

impl Default for MotionConfig {
    fn default() -> Self {
        Self {
            respect_reduced_motion: true,
            reduced: false,
        }
    }
}
