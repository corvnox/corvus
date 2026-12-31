// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level chrome frame paint orchestration.

use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::layout::compute_regions;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;
use window::ui::Canvas;

use super::controls;
use super::{context, drag, modal, palette_panel, panes, sidebar, status, tabs, workspaces};

/// Painted canvas plus recorded hit regions.
pub struct Painted {
    /// Full-window straight-alpha chrome canvas.
    pub canvas: Canvas,
    /// Hit regions recorded during painting.
    pub hit: HitMap,
}

/// Paints the complete Corvus chrome overlay and records hit regions.
pub fn paint(model: &ChromeModel, fonts: &mut UiFonts) -> Painted {
    let palette = Palette::from_theme(model.theme);
    let mut canvas = Canvas::new(model.width, model.height);
    let mut hit = HitMap::default();
    let regions = compute_regions(
        model.width,
        model.height,
        model.scale,
        &model.ui,
        model.sidebar.model.visible,
    );
    panes::paint(&mut canvas, &mut hit, model, &palette, &regions, fonts);
    sidebar::paint(&mut canvas, &mut hit, model, &palette, &regions, fonts);
    workspaces::paint(&mut canvas, &mut hit, model, &palette, &regions, fonts);
    tabs::paint(&mut canvas, &mut hit, model, &palette, &regions, fonts);
    status::paint(&mut canvas, model, &palette, &regions, fonts);
    if let Some(overlay) = &model.drag {
        drag::paint(&mut canvas, overlay, &palette, model.scale);
    }
    if let Some(menu) = &model.context {
        context::paint(&mut canvas, &mut hit, menu, model, &palette, fonts);
    }
    if let Some(palette_view) = &model.palette {
        palette_panel::paint(&mut canvas, &mut hit, palette_view, model, &palette, fonts);
    }
    if let Some(notice) = &model.notice {
        paint_notice(&mut canvas, notice, &palette, fonts, model);
    }
    if let Some(modal_view) = &model.modal {
        modal::paint(&mut canvas, &mut hit, modal_view, model, &palette, fonts);
    }
    Painted { canvas, hit }
}

fn paint_notice(
    canvas: &mut Canvas,
    notice: &str,
    palette: &Palette,
    fonts: &mut UiFonts,
    model: &ChromeModel,
) {
    let text = controls::fit_text(&mut fonts.small, notice, (420.0 * model.scale) as u32);
    let width = fonts.small.measure(&text).saturating_add(24);
    let height = (26.0 * model.scale).round().max(18.0) as u32;
    let rect = crate::geometry::Rect::new(
        (model.width as i32).saturating_sub(width as i32 + 14),
        (model.height as i32).saturating_sub(height as i32 + 30),
        width,
        height,
    );
    controls::panel(canvas, rect, palette.control_bg(), palette.border, 8.0);
    let y_center = rect.y + (rect.height / 2) as i32;
    controls::label(
        canvas,
        &mut fonts.small,
        &text,
        rect.x + 12,
        y_center,
        palette.fg,
        width,
    );
}
