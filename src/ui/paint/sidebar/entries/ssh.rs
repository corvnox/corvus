// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH profile entries with accent icons or unavailable fallback.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{keys, text};
use crate::model::sidebar::{SidebarItem, matches_query};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::common::{hint_row, row_at};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_ssh(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    rect: Rect,
    top: i32,
    bottom: i32,
    y: &mut i32,
    row_h: u32,
    fonts: &mut UiFonts,
) -> (usize, bool) {
    if !model.sidebar.ssh_visible {
        hint_row(
            canvas,
            palette,
            fonts,
            rect,
            top,
            bottom,
            y,
            row_h,
            text(model.lang, keys::common::SIDEBAR_SSH_UNAVAILABLE),
            false,
        );
        return (0, true);
    }
    let query = model.sidebar.model.query.clone();
    let mut shown = 0usize;
    for profile in &model.sidebar.ssh.profiles {
        let label = profile.label().to_owned();
        let detail = profile.destination();
        if !matches_query(&format!("{label} {detail}"), &query) {
            continue;
        }
        let color = profile
            .color
            .as_deref()
            .and_then(crate::theme::parse_hex)
            .map(|rgb| window::ui::Color::rgb(rgb[0], rgb[1], rgb[2]))
            .unwrap_or(palette.accent);
        if !row_at(
            canvas,
            hit,
            model,
            palette,
            fonts,
            rect,
            top,
            bottom,
            y,
            row_h,
            &label,
            &detail,
            SidebarItem::Ssh(profile.name.clone()),
            Some(color),
            false,
        ) {
            break;
        }
        shown += 1;
    }
    (shown, false)
}
