// SPDX-License-Identifier: GPL-3.0-or-later

//! Default 16-color ANSI palettes for dark and light presets.

pub(crate) const DARK_ANSI: [&str; 16] = [
    "#999999", "#e07070", "#70d870", "#d8d870", "#7090e8", "#d870d8", "#70d8d8", "#d8d8d8",
    "#b0b0b0", "#ff8888", "#88ff88", "#ffff88", "#88aaff", "#ff88ff", "#88ffff", "#ffffff",
];

pub(crate) const LIGHT_ANSI: [&str; 16] = [
    "#1c1c1c", "#aa2222", "#1f6b32", "#7a5c00", "#1f4f9c", "#8a2c8a", "#1b6b73", "#555555",
    "#444444", "#b42318", "#14532d", "#6b4f00", "#1e40af", "#7e22ce", "#0f5c63", "#2b2b2b",
];
