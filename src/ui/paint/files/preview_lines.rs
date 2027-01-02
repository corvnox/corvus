// SPDX-License-Identifier: GPL-3.0-or-later

//! Numbered monospace preview lines with bounded lexical colors.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::model::{FilesPreviewView, PreviewSpanKind};
use crate::ui::palette::Palette;

use super::super::controls;

pub(super) fn paint(
    canvas: &mut Canvas,
    preview: &FilesPreviewView,
    rect: Rect,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) {
    if preview.lines.is_empty() {
        return;
    }
    let line_h = fonts.mono.height() as i32 + (3.0 * s).round() as i32;
    let visible = (rect.height as i32 / line_h).max(1) as usize;
    let max_number = preview
        .lines
        .last()
        .map(|line| line.number)
        .unwrap_or(1)
        .to_string();
    let digit_w = fonts.mono.measure("0");
    let gutter = (max_number.len() as u32).saturating_mul(digit_w) + (14.0 * s) as u32;
    let mut y = rect.y;
    for line in preview.lines.iter().skip(preview.scroll).take(visible) {
        let center = y + line_h / 2;
        let number = line.number.to_string();
        let num_w = fonts.mono.measure(&number);
        controls::label(
            canvas,
            &mut fonts.mono,
            &number,
            rect.x + gutter as i32 - (10.0 * s) as i32 - num_w as i32,
            center,
            palette.muted.mix(palette.background, 25),
            num_w + 4,
        );
        let mut x = rect.x + gutter as i32;
        let mut remaining = rect.right().saturating_sub(x + 4).max(0) as u32;
        for span in &line.spans {
            if remaining == 0 {
                break;
            }
            let drawn = controls::label(
                canvas,
                &mut fonts.mono,
                &span.text,
                x,
                center,
                span_color(span.kind, palette),
                remaining,
            );
            x += drawn as i32;
            remaining = remaining.saturating_sub(drawn);
        }
        y += line_h;
    }
}

fn span_color(kind: PreviewSpanKind, palette: &Palette) -> window::ui::Color {
    match kind {
        PreviewSpanKind::Plain => palette.fg,
        PreviewSpanKind::Keyword => palette.accent,
        PreviewSpanKind::String => palette.success,
        PreviewSpanKind::Number => palette.attention,
        PreviewSpanKind::Comment => palette.muted,
    }
}
