// SPDX-License-Identifier: GPL-3.0-or-later

//! Files panel geometry shared by editor-style header, tree and preview.

use crate::geometry::Rect;
use crate::ui::model::ChromeModel;

pub(super) struct FilesLayout {
    pub rect: Rect,
    pub pad: i32,
    pub header_h: u32,
    pub filter: Rect,
    pub tree: Rect,
    pub tree_rows: Rect,
    pub preview: Rect,
    pub hint_y: i32,
}

pub(super) fn compute(model: &ChromeModel) -> FilesLayout {
    let s = model.scale;
    let width = ((1040.0 * s).round() as u32)
        .min(model.width.saturating_sub(64))
        .max(360);
    let height = ((640.0 * s).round() as u32)
        .min(model.height.saturating_sub(64))
        .max(260);
    let x = ((model.width.saturating_sub(width)) / 2) as i32;
    let y = ((model.height.saturating_sub(height)) / 2) as i32;
    let rect = Rect::new(x, y, width, height);
    let pad = (14.0 * s).round().max(8.0) as i32;
    let header_h = (34.0 * s).round().max(24.0) as u32;
    let hint_h = (16.0 * s).round().max(12.0) as u32;
    let body_top = rect.y + pad + header_h as i32 + (6.0 * s) as i32;
    let hint_y = rect.bottom() - pad - hint_h as i32;
    let body_bottom = hint_y - (6.0 * s) as i32;
    let body_h = (body_bottom - body_top).max(1) as u32;
    let inner_w = width.saturating_sub((pad as u32) * 2);
    let gap = (10.0 * s).round().max(6.0) as u32;
    let tree_min = (150.0 * s).round().max(120.0) as u32;
    let preview_min = (((220.0 * s).round() as u32).min(inner_w)).max(80);
    let tree_w = (((inner_w as f32) * 0.30) as u32)
        .max(tree_min.min(inner_w / 2))
        .min(inner_w.saturating_sub(gap + preview_min));
    let tree = Rect::new(rect.x + pad, body_top, tree_w, body_h);
    let preview_w = inner_w.saturating_sub(tree_w + gap);
    let preview = Rect::new(tree.right() + gap as i32, body_top, preview_w, body_h);
    let fp = (8.0 * s).round().max(6.0) as u32;
    let filter_h = (28.0 * s).round().max(24.0) as u32;
    let filter = Rect::new(
        tree.x + fp as i32,
        tree.y + fp as i32,
        tree.width.saturating_sub(fp * 2),
        filter_h,
    );
    let rows_top = filter.bottom() + (6.0 * s) as i32;
    let tree_rows = Rect::new(
        tree.x + (4.0 * s) as i32,
        rows_top,
        tree.width.saturating_sub((8.0 * s) as u32),
        (tree.bottom() - (4.0 * s) as i32 - rows_top).max(0) as u32,
    );
    FilesLayout {
        rect,
        pad,
        header_h,
        filter,
        tree,
        tree_rows,
        preview,
        hint_y,
    }
}
