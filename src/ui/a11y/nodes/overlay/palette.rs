// SPDX-License-Identifier: GPL-3.0-or-later

//! Palette, context menu and notice nodes.

use crate::i18n::{keys, text};
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;

use super::super::super::model::{A11yNode, A11yRole};

pub(super) fn push_palette_and_context(
    nodes: &mut Vec<A11yNode>,
    model: &ChromeModel,
    hit: &HitMap,
) {
    if let Some(palette) = &model.palette {
        nodes.push(A11yNode {
            id: String::from("palette"),
            role: A11yRole::Dialog,
            name: text(model.lang, keys::a11y::A11Y_PALETTE).to_owned(),
            description: palette.query.clone(),
            expanded: None,
            selected: true,
            focused: true,
            bounds: None,
        });
        for (index, item) in palette.items.iter().enumerate() {
            let bounds = hit
                .palette_rows
                .get(index.saturating_sub(hit.palette_offset))
                .copied();
            nodes.push(A11yNode {
                id: format!("palette-item-{index}"),
                role: A11yRole::Button,
                name: item.title.clone(),
                description: format!("{} {}", item.description, item.shortcut),
                expanded: None,
                selected: index == palette.selected,
                focused: false,
                bounds,
            });
        }
    }
    if let Some(menu) = &model.context {
        nodes.push(A11yNode {
            id: String::from("context-menu"),
            role: A11yRole::Menu,
            name: String::from("menu"),
            description: String::new(),
            expanded: None,
            selected: true,
            focused: true,
            bounds: None,
        });
        for (index, item) in menu.items.iter().enumerate() {
            let bounds = hit
                .context_rows
                .get(index.saturating_sub(hit.context_offset))
                .copied();
            nodes.push(A11yNode {
                id: format!("context-item-{index}"),
                role: A11yRole::MenuItem,
                name: item.label.clone(),
                description: String::new(),
                expanded: None,
                selected: menu.hover == Some(index),
                focused: false,
                bounds,
            });
        }
    }
    for (index, notice) in model.notices.iter().enumerate() {
        nodes.push(A11yNode {
            id: format!("notice-{index}"),
            role: A11yRole::Text,
            name: notice.clone(),
            description: text(model.lang, keys::a11y::A11Y_NOTICE).to_owned(),
            expanded: None,
            selected: false,
            focused: false,
            bounds: None,
        });
    }
}
