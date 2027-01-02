// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme panel 2.0 box, header, preview, controls, token list and footer.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{keys, text};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::layout::centered_modal;
use crate::ui::model::{ChromeModel, ThemeView};
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

/// Paints the grouped theme panel with live preview and bounded token list.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &ThemeView,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let slide = ((1.0 - model.motion.overlay) * 6.0 * s) as i32;
    let base = centered_modal(
        model.width,
        model.height,
        (660.0 * s).round() as u32,
        (720.0 * s).round() as u32,
    );
    let rect = Rect::new(base.x, base.y + slide, base.width, base.height);
    controls::panel(
        canvas,
        rect,
        palette.modal_bg,
        palette.border,
        (12.0 * s).max(4.0),
    );
    let pad = (16.0 * s).round().max(8.0) as i32;
    let inner_w = rect.width.saturating_sub(pad as u32 * 2);
    controls::label(
        canvas,
        &mut fonts.title,
        text(model.lang, keys::layout::THEME_TITLE),
        rect.x + pad,
        rect.y + pad + 8,
        palette.fg,
        inner_w.saturating_sub((48.0 * s) as u32),
    );
    let close_size = (24.0 * s).round().max(24.0) as u32;
    let close = Rect::new(
        rect.right() - pad - close_size as i32,
        rect.y + pad,
        close_size,
        close_size,
    );
    super::super::close::paint(canvas, hit, close, palette, s);
    let mut y = rect.y + pad + (28.0 * s) as i32;
    y = super::preview::paint(canvas, hit, view, rect, pad, inner_w, y, palette, fonts, s);
    y = super::presets::paint(canvas, hit, view, rect, pad, inner_w, y, palette, fonts, s);
    y = super::numeric::paint(canvas, hit, view, rect, pad, inner_w, y, palette, fonts, s);
    y = super::options::paint(canvas, hit, view, rect, pad, inner_w, y, palette, fonts, s);
    y = super::actions::paint(
        canvas, hit, rect, pad, inner_w, y, palette, fonts, s, model.lang,
    );
    let footer_h = (34.0 * s).round() as i32;
    let error_h = if view.error.is_some() {
        (18.0 * s) as i32
    } else {
        0
    };
    let tokens_bottom = rect.bottom() - pad - footer_h - error_h - (6.0 * s) as i32;
    let tokens_top = y + (4.0 * s) as i32;
    if tokens_bottom > tokens_top {
        let area = Rect::new(
            rect.x + pad,
            tokens_top,
            inner_w,
            (tokens_bottom - tokens_top) as u32,
        );
        super::tokens::paint(canvas, hit, view, area, palette, fonts, model);
    }
    super::footer::paint_footer(
        canvas, hit, view, rect, pad, inner_w, palette, fonts, s, model.lang,
    );
}
