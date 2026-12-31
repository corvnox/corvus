// SPDX-License-Identifier: GPL-3.0-or-later

//! App-level accessibility tree snapshot built from the painted frame.

use crate::ui::a11y::{A11yTree, build};

use super::state::CorvusApp;

impl CorvusApp {
    /// Builds the semantic accessibility tree for the last painted hit map.
    #[must_use]
    pub fn accessibility_tree(&self) -> A11yTree {
        let model = self.build_chrome_model(self.size.0, self.size.1);
        build(&model, &self.hit)
    }
}
