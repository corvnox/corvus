// SPDX-License-Identifier: GPL-3.0-or-later

//! Files panel frame: islands, header, filter, tree, preview and hint.

use window::ui::Canvas;

use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeModel, FilesView};
use crate::ui::palette::Palette;

use super::super::controls;
use super::layout;
use super::{filter, header, preview, tree};

pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &FilesView,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let layout = layout::compute(model);
    hit.file_panel = Some(layout.rect);
    canvas.shadow(
        layout.rect.x as f32,
        layout.rect.y as f32 + 10.0 * s,
        layout.rect.width as f32,
        layout.rect.height as f32,
        (14.0 * s).max(8.0),
        28.0 * s,
        palette.shadow.with_alpha(190),
    );
    controls::panel(
        canvas,
        layout.rect,
        palette.popup_bg,
        palette.border.with_alpha(170),
        (14.0 * s).max(8.0),
    );
    header::paint(canvas, hit, view, &layout, model, palette, fonts);
    let tree_fill = palette.chrome_bg.mix(palette.background, 35);
    let island_border = palette.border.mix(palette.background, 30);
    controls::panel(
        canvas,
        layout.tree,
        tree_fill,
        island_border,
        (10.0 * s).max(5.0),
    );
    controls::panel(
        canvas,
        layout.preview,
        palette.background,
        island_border,
        (10.0 * s).max(5.0),
    );
    filter::paint(canvas, view, layout.filter, palette, fonts, s);
    tree::paint(canvas, hit, view, layout.tree_rows, palette, fonts, s);
    preview::paint(canvas, hit, view, layout.preview, palette, fonts, s, model);
    controls::label(
        canvas,
        &mut fonts.small,
        &view.hint,
        layout.rect.x + layout.pad,
        layout.hint_y,
        palette.muted,
        layout.rect.width.saturating_sub((layout.pad as u32) * 2),
    );
}
