// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings panel geometry shared by header, rows and footer painters.

use crate::geometry::Rect;
use crate::ui::model::ChromeModel;

/// Computed settings panel rectangles.
pub(super) struct Layout {
    pub rect: Rect,
    pub pad: i32,
    pub header_h: u32,
    pub filter: Rect,
    pub body: Rect,
    pub hint_y: i32,
    pub button_y: i32,
    pub button_h: u32,
    pub button_w: u32,
}

pub(super) fn compute(model: &ChromeModel, has_error: bool) -> Layout {
    let scale = model.scale;
    let width = ((760.0 * scale).round() as u32)
        .min(model.width.saturating_sub(32))
        .max(320);
    let height = ((560.0 * scale).round() as u32)
        .min(model.height.saturating_sub(32))
        .max(240);
    let x = ((model.width.saturating_sub(width)) / 2) as i32;
    let y = ((model.height.saturating_sub(height)) / 2) as i32;
    let rect = Rect::new(x, y, width, height);
    let pad = (12.0 * scale).round().max(6.0) as i32;
    let header_h = (28.0 * scale).round().max(22.0) as u32;
    let filter_h = (28.0 * scale).round().max(24.0) as u32;
    let hint_h = (16.0 * scale).round().max(12.0) as u32;
    let button_h = (26.0 * scale).round().max(22.0) as u32;
    let button_w = (96.0 * scale).round().max(64.0) as u32;
    let filter = Rect::new(
        rect.x + pad,
        rect.y + pad + header_h as i32 + pad / 2,
        width.saturating_sub((pad as u32) * 2),
        filter_h,
    );
    let hint_y = rect.bottom() - pad - hint_h as i32;
    let button_y = hint_y - button_h as i32 - pad / 2;
    let error_shift = if has_error { (18.0 * scale) as i32 } else { 0 };
    let body_top = filter.bottom() + pad / 2;
    let body_bottom = (button_y - pad / 2 - error_shift).max(body_top + 1);
    let body = Rect::new(
        rect.x + pad,
        body_top,
        width.saturating_sub((pad as u32) * 2),
        (body_bottom - body_top).max(1) as u32,
    );
    Layout {
        rect,
        pad,
        header_h,
        filter,
        body,
        hint_y,
        button_y,
        button_h,
        button_w,
    }
}
