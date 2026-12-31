// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH modal frame: box, header, content dispatch and footer.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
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
    let rect = centered_modal(
        model.width,
        model.height,
        (700.0 * s).round() as u32,
        (560.0 * s).round() as u32,
    );
    controls::panel(
        canvas,
        rect,
        palette.chrome_bg,
        palette.border,
        (12.0 * s).max(4.0),
    );
    let pad = (16.0 * s).round().max(8.0) as i32;
    let inner_w = rect.width.saturating_sub(pad as u32 * 2);
    controls::label(
        canvas,
        &mut fonts.title,
        "Gestionar SSH",
        rect.x + pad,
        rect.y + pad + 8,
        palette.fg,
        inner_w.saturating_sub((48.0 * s) as u32),
    );
    let close = Rect::new(
        rect.right() - pad - (24.0 * s) as i32,
        rect.y + pad,
        (24.0 * s).round().max(16.0) as u32,
        (24.0 * s).round().max(16.0) as u32,
    );
    controls::button(
        canvas,
        &mut fonts.small,
        close,
        "x",
        palette.control_bg(),
        palette.fg,
        5.0,
    );
    hit.modal.push((close, ModalHit::Close));
    footer::paint_helper(canvas, view, rect, pad, palette, fonts);
    let content = Rect::new(
        rect.x + pad,
        rect.y + pad + (30.0 * s) as i32,
        inner_w,
        rect.height.saturating_sub((78.0 * s) as u32 + pad as u32),
    );
    if let Some(confirm_view) = &view.confirm {
        confirm::paint(canvas, hit, confirm_view, content, palette, fonts, s);
    } else if let Some(edit) = &view.edit {
        form::paint(canvas, hit, edit, content, palette, fonts, s);
    } else {
        list::paint(canvas, hit, view, content, palette, fonts, s);
    }
    footer::paint_footer(canvas, view, rect, pad, palette, fonts, s);
}
