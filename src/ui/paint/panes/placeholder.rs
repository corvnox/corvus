// SPDX-License-Identifier: GPL-3.0-or-later

//! Placeholder text and status icon for pending, exited, detached or empty panes.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::pane::PaneStatus;
use crate::ui::fonts::UiFonts;
use crate::ui::icons;
use crate::ui::model::{ChromeModel, PanePaint};
use crate::ui::palette::Palette;

use super::super::controls;

/// Paints a message panel inside a pane without a live rendered surface.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_placeholder(
    canvas: &mut Canvas,
    inner: Rect,
    info: &PanePaint,
    active: bool,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    if inner.is_empty() {
        return;
    }
    canvas.fill_rect(
        inner.x,
        inner.y,
        inner.width as i32,
        inner.height as i32,
        palette.pane_bg,
    );
    let (title, hint) = super::placeholder_text::placeholder_text(info, model);
    let center_y = inner.y + inner.height as i32 / 2;
    let max_w = inner.width.saturating_sub(24);
    let x = inner.x + 12;
    let icon_size = (28.0 * model.scale).round().max(16.0) as u32;
    let icon_rect = Rect::new(
        inner.x + (inner.width.saturating_sub(icon_size)) as i32 / 2,
        center_y - (24.0 * model.scale) as i32 - icon_size as i32,
        icon_size,
        icon_size,
    );
    let icon_color = if active {
        palette.accent
    } else {
        palette.muted
    };
    match info.status {
        PaneStatus::Pending => icons::terminal_ssh(canvas, icon_rect, palette.warning, model.scale),
        PaneStatus::Exited(_) => icons::status_shape(
            canvas,
            icon_rect,
            PaneStatus::Exited(None),
            palette,
            model.scale,
        ),
        PaneStatus::Detached => icons::status_shape(
            canvas,
            icon_rect,
            PaneStatus::Detached,
            palette,
            model.scale,
        ),
        PaneStatus::Running => icons::terminal_local(canvas, icon_rect, icon_color, model.scale),
    }
    let color = if active { palette.fg } else { palette.muted };
    controls::label(
        canvas,
        &mut fonts.title,
        &title,
        x,
        center_y - 11,
        color,
        max_w,
    );
    controls::label(
        canvas,
        &mut fonts.small,
        &hint,
        x,
        center_y + 11,
        palette.muted,
        max_w,
    );
}
