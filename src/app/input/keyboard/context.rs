// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu keyboard navigation (arrows, Home/End, Enter, Escape).

use winit::keyboard::{Key, NamedKey};

use crate::app::state::CorvusApp;

/// Handles key input for an open context menu; returns true if consumed.
pub(super) fn key(app: &mut CorvusApp, logical: &Key, escape: bool) -> bool {
    let Some(menu) = app.context.as_mut() else {
        return false;
    };
    let enabled: Vec<usize> = menu
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| item.enabled)
        .map(|(index, _)| index)
        .collect();
    let count = menu.items.len();
    if count == 0 || enabled.is_empty() {
        app.context = None;
        app.dirty = true;
        return true;
    }
    let current = menu.hover.unwrap_or(0).min(count - 1);
    match logical {
        _ if escape => {
            app.context = None;
        }
        Key::Named(NamedKey::ArrowDown) => {
            menu.hover = Some((current + 1) % count);
        }
        Key::Named(NamedKey::ArrowUp) => {
            menu.hover = Some((current + count - 1) % count);
        }
        Key::Named(NamedKey::Home) => menu.hover = Some(0),
        Key::Named(NamedKey::End) => menu.hover = Some(count - 1),
        Key::Named(NamedKey::Enter) => {
            let action = menu
                .items
                .get(current)
                .filter(|item| item.enabled)
                .map(|item| item.action.clone());
            app.context = None;
            if let Some(action) = action {
                app.dispatch_context(action);
            }
            app.dirty = true;
            return true;
        }
        _ => return true,
    }
    if let Some(menu) = app.context.as_mut() {
        let hover = menu.hover.unwrap_or(0);
        let window = 12usize;
        if hover < menu.scroll {
            menu.scroll = hover;
        } else if hover >= menu.scroll + window {
            menu.scroll = hover + 1 - window;
        }
    }
    app.dirty = true;
    true
}
