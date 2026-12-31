// SPDX-License-Identifier: GPL-3.0-or-later

//! Physical-pixel rectangles and points shared by layout, hit testing and painting.

/// Axis-aligned rectangle in physical window pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

impl Rect {
    /// Creates a rectangle.
    #[must_use]
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Right edge (exclusive).
    #[must_use]
    pub const fn right(self) -> i32 {
        self.x.saturating_add(self.width as i32)
    }

    /// Bottom edge (exclusive).
    #[must_use]
    pub const fn bottom(self) -> i32 {
        self.y.saturating_add(self.height as i32)
    }

    /// Whether the point lies inside the rectangle.
    #[must_use]
    pub const fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.right() && y < self.bottom()
    }

    /// Shrinks the rectangle by `amount` on every side, clamping to empty.
    #[must_use]
    pub fn inset(self, amount: u32) -> Self {
        let double = amount.saturating_mul(2);
        let width = self.width.saturating_sub(double);
        let height = self.height.saturating_sub(double);
        Self {
            x: self.x.saturating_add(amount as i32),
            y: self.y.saturating_add(amount as i32),
            width,
            height,
        }
    }

    /// Whether the rectangle has zero width or height.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }
}
