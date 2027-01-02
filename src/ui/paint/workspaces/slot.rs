// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace slot: selected surface, icon, title and close target.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::theme::{ResolvedTheme, parse_hex};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::WorkspaceHit;
use crate::ui::model::WorkspaceTabItem;
use crate::ui::palette::Palette;

use super::{indicator, slot_meta};
use crate::ui::paint::controls;

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint(
    canvas: &mut Canvas,
    item: &WorkspaceTabItem,
    rect: Rect,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
    close_size: u32,
    theme: &ResolvedTheme,
    hovered: bool,
    pressed: bool,
    close_hovered: bool,
    hover_phase: f32,
) -> WorkspaceHit {
    let radius = (theme.radius.min(10) as f32 * scale).max(6.0);
    let accent = item
        .accent
        .as_deref()
        .and_then(parse_hex)
        .map(|rgb| Color::rgb(rgb[0], rgb[1], rgb[2]))
        .unwrap_or(palette.workspace_dot);
    let inner = Rect::new(
        rect.x + 3,
        rect.y + 4,
        rect.width.saturating_sub(6),
        rect.height.saturating_sub(8),
    );
    if item.active {
        indicator::paint_selected(canvas, inner, accent, palette, scale, radius);
    } else if pressed || hovered {
        let alpha = (255.0 * hover_phase.clamp(0.0, 1.0)) as u8;
        let color = if pressed {
            palette.pressed_overlay
        } else {
            palette.hover_overlay
        };
        controls::panel(
            canvas,
            inner,
            color.with_alpha(alpha),
            Color::TRANSPARENT,
            radius,
        );
    }
    let pad = (8.0 * scale).round().max(4.0) as i32;
    let center = rect.y + (rect.height / 2) as i32;
    indicator::paint_icon(canvas, item, inner, pad, accent, palette, scale);
    let close = slot_meta::paint(
        canvas,
        item,
        inner,
        rect,
        pad,
        close_size,
        center,
        palette,
        fonts,
        scale,
        close_hovered,
    );
    WorkspaceHit {
        rect,
        workspace: item.workspace,
        close: Some(close),
    }
}
