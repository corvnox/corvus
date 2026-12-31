// SPDX-License-Identifier: GPL-3.0-or-later

//! Placeholder text for pending, exited or detached panes.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::pane::PaneStatus;
use crate::ui::fonts::UiFonts;
use crate::ui::model::PanePaint;
use crate::ui::palette::Palette;

use super::super::controls;

/// Paints a message panel inside a pane without a live rendered surface.
pub(super) fn paint_placeholder(
    canvas: &mut Canvas,
    inner: Rect,
    info: &PanePaint,
    active: bool,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    if inner.is_empty() {
        return;
    }
    let fill = palette.background.mix(palette.chrome_bg, 55);
    canvas.fill_rect(
        inner.x,
        inner.y,
        inner.width as i32,
        inner.height as i32,
        fill,
    );
    let (title, hint) = match info.status {
        PaneStatus::Pending => (
            format!("SSH pendiente: {}", info.label),
            String::from("Pulsa Enter o clic para conectar (se pide confirmacion)"),
        ),
        PaneStatus::Exited(_) => (
            format!("Sesion finalizada: {}", info.label),
            String::from("Cierra la pestana o pulsa Enter para reabrir"),
        ),
        PaneStatus::Detached => (
            format!("Sesion separada: {}", info.label),
            String::from("Usa Ctrl+Shift+O para reattach"),
        ),
        PaneStatus::Running => (info.label.clone(), info.detail.clone()),
    };
    let center_y = inner.y + inner.height as i32 / 2;
    let max_w = inner.width.saturating_sub(24);
    let x = inner.x + 12;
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
