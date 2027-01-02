// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu item and open popup state.

use crate::geometry::Rect;

use super::action::ContextAction;
use super::target::ContextTarget;

/// One clickable item in a context menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextMenuItem {
    /// Display label.
    pub label: String,
    /// Action dispatched on activation.
    pub action: ContextAction,
    /// Whether the action is destructive/needs confirmation.
    pub danger: bool,
    /// Whether the action can currently be invoked.
    pub enabled: bool,
}

/// Open context menu position, target and item list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextMenuState {
    /// Right-clicked element target.
    pub target: ContextTarget,
    /// Pointer x in physical pixels.
    pub x: i32,
    /// Pointer y in physical pixels.
    pub y: i32,
    /// Built menu items.
    pub items: Vec<ContextMenuItem>,
    /// Hovered/keyboard-selected item index.
    pub hover: Option<usize>,
    /// First visible item index when scrolled.
    pub scroll: usize,
    /// Computed popup rectangle from the last paint.
    pub bounds: Rect,
}

impl ContextMenuState {
    /// Builds a popup state for `target` at `(x, y)` in `lang`.
    #[must_use]
    pub fn open(target: ContextTarget, x: i32, y: i32, lang: crate::i18n::Language) -> Self {
        let items = super::build_items(&target, lang);
        Self {
            target,
            x,
            y,
            items,
            hover: Some(0),
            scroll: 0,
            bounds: Rect::default(),
        }
    }
}
