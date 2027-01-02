// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level chrome frame paint orchestration.

use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::layout::{compute_regions, zen_regions};
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;
use window::ui::Canvas;

use super::{
    context, detached, drag, files, focus, layouts, modal, palette_panel, panes, settings, sidebar,
    status, tabs, text, tooltip, welcome, workspaces,
};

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
    let regions = if model.zen {
        zen_regions(model.width, model.height)
    } else {
        compute_regions(
            model.width,
            model.height,
            model.scale,
            &model.ui,
            model.sidebar.model.visible,
        )
    };
    panes::paint(&mut canvas, &mut hit, model, &palette, &regions, fonts);
    text::paint(&mut canvas, model, &palette, fonts);
    sidebar::paint(&mut canvas, &mut hit, model, &palette, &regions, fonts);
    workspaces::paint(&mut canvas, &mut hit, model, &palette, &regions, fonts);
    tabs::paint(&mut canvas, &mut hit, model, &palette, &regions, fonts);
    status::paint(&mut canvas, model, &palette, &regions, fonts);
    focus::paint(&mut canvas, &mut hit, model, &palette, &regions);
    if let Some(overlay) = &model.drag {
        drag::paint(&mut canvas, overlay, &palette, fonts, model.scale);
    }
    if let Some(menu) = &model.context {
        context::paint(&mut canvas, &mut hit, menu, model, &palette, fonts);
    }
    if let Some(palette_view) = &model.palette {
        palette_panel::paint(&mut canvas, &mut hit, palette_view, model, &palette, fonts);
    }
    if let Some(files_view) = &model.files {
        files::paint(&mut canvas, &mut hit, files_view, model, &palette, fonts);
    }
    if let Some(settings_view) = &model.settings {
        settings::paint(&mut canvas, &mut hit, settings_view, model, &palette, fonts);
    }
    if let Some(welcome_view) = &model.welcome {
        welcome::paint(&mut canvas, &mut hit, welcome_view, model, &palette, fonts);
    }
    if let Some(layouts_view) = &model.layouts {
        layouts::paint(&mut canvas, &mut hit, layouts_view, model, &palette, fonts);
    }
    if let Some(detached_view) = &model.detached {
        detached::paint(&mut canvas, &mut hit, detached_view, model, &palette, fonts);
    }
    tooltip::paint(&mut canvas, &mut hit, model, &palette, fonts);
    super::notice::paint(&mut canvas, model, &palette, fonts);
    if let Some(modal_view) = &model.modal {
        modal::paint(&mut canvas, &mut hit, modal_view, model, &palette, fonts);
    }
    Painted { canvas, hit }
}
