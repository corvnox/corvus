// SPDX-License-Identifier: GPL-3.0-or-later

//! Contextual pane actions and enabling/disabling rules for text actions.

use crate::app::state::CorvusApp;
use crate::model::context::ContextAction;

impl CorvusApp {
    /// Adjusts context menu item enabled flags from live pane state.
    pub fn adjust_context_enabled(&mut self) {
        let Some(menu) = self.context.as_ref() else {
            return;
        };
        let flags: Vec<bool> = menu
            .items
            .iter()
            .map(|item| match &item.action {
                ContextAction::CopySelection(pane) => self
                    .text
                    .panes
                    .get(pane)
                    .is_some_and(|state| state.selection.normalized().is_some()),
                ContextAction::PasteClipboard(pane) => self
                    .runtimes
                    .get(pane)
                    .is_some_and(|runtime| runtime.is_live()),
                _ => true,
            })
            .collect();
        if let Some(menu) = self.context.as_mut() {
            for (item, enabled) in menu.items.iter_mut().zip(flags) {
                if matches!(
                    item.action,
                    ContextAction::CopySelection(_) | ContextAction::PasteClipboard(_)
                ) {
                    item.enabled = enabled;
                }
            }
        }
    }
}
