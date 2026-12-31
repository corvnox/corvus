// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus UI: palette, fonts, paint model, hit map and chrome painting.

pub mod a11y;
pub mod fonts;
pub mod hit;
pub mod icons;
pub mod layout;
pub mod model;
pub mod motion;
pub mod paint;
pub mod palette;

pub use fonts::UiFonts;
pub use hit::{DividerHit, HitMap, ModalHit, TabHit};
pub use palette::Palette;
