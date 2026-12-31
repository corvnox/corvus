// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_types::Rgb8;

use crate::config::ThemeConfig;

use super::*;

#[test]
fn berlin_defaults_have_dark_grey_borders_and_black_background() {
    let theme = ResolvedTheme::berlin();
    assert_eq!(theme.background, Rgb8::new(0, 0, 0));
    assert_eq!(theme.border, Rgb8::new(0x33, 0x33, 0x33));
    assert_eq!(theme.divider, Rgb8::new(0x26, 0x26, 0x26));
    assert_eq!(theme.opacity, 1.0);
    assert_eq!(theme.render_theme().background, Some(Rgb8::new(0, 0, 0)));
}

#[test]
fn preset_and_explicit_overrides_resolve_correctly() {
    let config = ThemeConfig {
        preset: ThemePreset::Dracula,
        border: Some("#112233".to_owned()),
        ..ThemeConfig::default()
    };
    let theme = ResolvedTheme::resolve(&config);
    assert_eq!(theme.border, Rgb8::new(0x11, 0x22, 0x33));
    assert_eq!(theme.background, Rgb8::new(0x28, 0x2a, 0x36));
    let bad = ThemeConfig {
        border: Some("nope".to_owned()),
        ..ThemeConfig::default()
    };
    assert_eq!(
        ResolvedTheme::resolve(&bad).border,
        Rgb8::new(0x33, 0x33, 0x33)
    );
}

#[test]
fn hex_parser_is_strict_and_presets_cycle() {
    assert_eq!(parse_hex("#0a1B2c"), Some([0x0a, 0x1b, 0x2c]));
    assert_eq!(parse_hex("#fff"), None);
    assert_eq!(parse_hex("0a1b2c"), None);
    assert_eq!(parse_hex("#zzzzzz"), None);
    assert_eq!(ThemePreset::Berlin.next(), ThemePreset::London);
    assert_eq!(
        ThemePreset::parse("solarized_dark"),
        Some(ThemePreset::SolarizedDark)
    );
    let c = ThemeConfig::default();
    assert_eq!(ResolvedTheme::resolve(&c).preset_label(), "berlin");
}
