// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH modal frame: box, localized header, content dispatch and footer.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{keys, text};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::layout::centered_modal;
use crate::ui::model::{ChromeModel, SshView};
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

use super::{confirm, footer, form, list};

/// Paints the SSH manager modal list, edit form or connect confirmation.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &SshView,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let slide = ((1.0 - model.motion.overlay) * 6.0 * s) as i32;
    let base = centered_modal(
        model.width,
        model.height,
        (700.0 * s).round() as u32,
        (560.0 * s).round() as u32,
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
        text(model.lang, keys::ssh::SSH_TITLE),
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
    footer::paint_helper(canvas, view, rect, pad, palette, fonts, model.lang);
    let content = Rect::new(
        rect.x + pad,
        rect.y + pad + (30.0 * s) as i32,
        inner_w,
        rect.height.saturating_sub((78.0 * s) as u32 + pad as u32),
    );
    if let Some(confirm_view) = &view.confirm {
        confirm::paint(
            canvas,
            hit,
            confirm_view,
            content,
            palette,
            fonts,
            s,
            model.lang,
        );
    } else if let Some(edit) = &view.edit {
        form::paint(canvas, hit, edit, content, palette, fonts, s, model.lang);
    } else {
        list::paint(canvas, hit, view, content, palette, fonts, s, model.lang);
    }
    footer::paint_footer(canvas, view, rect, pad, palette, fonts, s);
}
