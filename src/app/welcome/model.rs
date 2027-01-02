// SPDX-License-Identifier: GPL-3.0-or-later

//! Welcome panel selection state.

/// Open welcome overlay state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WelcomeState {
    /// Selected quick action/recent row index.
    pub selected: usize,
}
