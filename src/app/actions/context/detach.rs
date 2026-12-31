// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab detach action (session state saved before closing the tab).

use crate::model::ids::TabId;

use super::super::super::state::CorvusApp;

impl CorvusApp {
    /// Detaches a tab: saves its state and closes it.
    pub fn detach_tab(&mut self, tab: TabId) {
        let title = self
            .workspace
            .tab(tab)
            .map(|tab| tab.title.clone())
            .unwrap_or_default();
        self.persist();
        self.close_tab(tab);
        self.notice = Some(format!("sesion separada: {title} (estado guardado)"));
    }
}
