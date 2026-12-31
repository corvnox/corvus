// SPDX-License-Identifier: GPL-3.0-or-later

//! Flat or subtle vertical gradient chrome surface filling.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::ui::palette::Palette;

/// Fills a chrome surface respecting the theme background mode.
pub(crate) fn fill(canvas: &mut Canvas, rect: Rect, base: Color, palette: &Palette) {
    if rect.is_empty() {
        return;
    }
    if !palette.gradient {
        canvas.fill_rect(rect.x, rect.y, rect.width as i32, rect.height as i32, base);
        return;
    }
    let top = if palette.light {
        base.mix(Color::WHITE, 35)
    } else {
        base.mix(Color::WHITE, 6)
    };
    let bottom = if palette.light {
        base.mix(Color::BLACK, 6)
    } else {
        base.mix(Color::BLACK, 14)
    };
    let steps = (rect.height / 2).clamp(1, 64);
    let step_h = (rect.height as f32 / steps as f32).ceil().max(1.0) as i32;
    for index in 0..steps {
        let percent = (index * 100 / steps.saturating_sub(1).max(1)) as u8;
        let color = top.mix(bottom, percent);
        let y = rect.y + (index as i32 * step_h);
        let h = step_h.min(rect.bottom().saturating_sub(y));
        if h <= 0 {
            break;
        }
        canvas.fill_rect(rect.x, y, rect.width as i32, h, color);
    }
}
