// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal row title, detail text and localized kind label painting.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{Language, keys, text};
use crate::ui::fonts::UiFonts;
use crate::ui::model::SidebarTerminalRow;
use crate::ui::palette::Palette;

use super::super::super::controls::{self, TextWeight};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    palette: &Palette,
    fonts: &mut UiFonts,
    lang: Language,
    rect: Rect,
    data: &SidebarTerminalRow,
    title_x: i32,
    max_w: u32,
    editing: Option<&str>,
) {
    if let Some(value) = editing {
        let field = Rect::new(
            title_x,
            rect.y + 3,
            max_w.max(48),
            rect.height.saturating_sub(6),
        );
        controls::field(canvas, &mut fonts.body, field, value, true, "", palette);
        return;
    }
    let title_center = rect.y + (rect.height as f32 * 0.36) as i32;
    let detail_center = rect.y + (rect.height as f32 * 0.70) as i32;
    let title_color = if data.active {
        palette.tab_active_fg
    } else {
        palette.fg
    };
    controls::label_weighted(
        canvas,
        &mut fonts.body,
        &data.title,
        title_x,
        title_center,
        title_color,
        max_w,
        if data.active {
            TextWeight::Strong
        } else {
            TextWeight::Medium
        },
    );
    let kind_key = if data.kind == "ssh" {
        keys::common::SIDEBAR_KIND_SSH
    } else {
        keys::common::SIDEBAR_KIND_LOCAL
    };
    let kind = text(lang, kind_key);
    let detail = if data.detail.is_empty() || data.detail == kind {
        kind.to_owned()
    } else {
        format!("{kind} · {}", data.detail)
    };
    controls::label(
        canvas,
        &mut fonts.small,
        &detail,
        title_x,
        detail_center,
        palette.muted,
        max_w,
    );
}
