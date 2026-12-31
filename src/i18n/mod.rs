// SPDX-License-Identifier: GPL-3.0-or-later

//! Internationalization (EN/ES parity, EN default, fallback to EN).

mod catalog;
mod language;
mod lookup;
#[cfg(test)]
mod tests;

pub mod keys;

pub use language::{Language, LanguageSetting, resolve};
pub use lookup::{format, text};
