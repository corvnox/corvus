// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_types::Rgb8;

use crate::config::ThemeConfig;

use super::*;
#[test]
fn berlin_defaults_have_dark_grey_borders_and_black_background() {
    let theme = ResolvedTheme::berlin();
    assert_eq!(theme.background, Rgb8::new(0x0e, 0x0f, 0x12));
    assert_eq!(theme.border, Rgb8::new(0x2a, 0x2d, 0x36));
    assert_eq!(theme.divider, Rgb8::new(0x22, 0x25, 0x2e));
    assert_eq!(theme.opacity, 1.0);
    assert_eq!(
        theme.render_theme().background,
        Some(theme.island_surface())
    );
    assert_ne!(theme.island_surface(), theme.background);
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
        Rgb8::new(0x2a, 0x2d, 0x36)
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

#[test]
fn new_surface_and_state_tokens_override_and_clamp() {
    let config = ThemeConfig {
        preset: ThemePreset::Berlin,
        sidebar_row_hover: Some("#123456".to_owned()),
        divider_active: Some("#abcdef".to_owned()),
        divider_visual_width: 3,
        divider_radius: 2,
        background_mode: crate::theme::BackgroundMode::Gradient,
        ..ThemeConfig::default()
    };
    let theme = ResolvedTheme::resolve(&config);
    assert_eq!(theme.sidebar_row_hover, Rgb8::new(0x12, 0x34, 0x56));
    assert_eq!(theme.divider_active, Rgb8::new(0xab, 0xcd, 0xef));
    assert_eq!(theme.divider_visual_width, 3);
    assert_eq!(theme.divider_radius, 2);
    assert_eq!(
        theme.background_mode,
        crate::theme::BackgroundMode::Gradient
    );
    let mut other = config.clone();
    other.clear_overrides();
    assert_eq!(other.sidebar_row_hover, None);
    assert_eq!(other.divider_active, None);
}

#[test]
fn high_contrast_tokens_force_opaque_and_clear_states() {
    use crate::ui::palette::Palette;
    let config = ThemeConfig {
        high_contrast: true,
        opacity: 0.7,
        background_mode: crate::theme::BackgroundMode::Gradient,
        ..ThemeConfig::default()
    };
    let resolved = ResolvedTheme::resolve(&config);
    assert!(resolved.high_contrast);
    let palette = Palette::from_theme(resolved);
    assert!(palette.high_contrast);
    assert_eq!(palette.muted, palette.fg);
    assert_eq!(palette.border, palette.focus_ring);
    assert_eq!(palette.indicator, palette.focus_ring);
    assert!(palette.scrim.a >= 200);
}
