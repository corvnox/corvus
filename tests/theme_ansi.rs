// SPDX-License-Identifier: GPL-3.0-or-later

use corvus::config::ThemeConfig;
use corvus::platform::SystemAppearance;
use corvus::theme::{
    MAX_THEME_TOML_BYTES, ResolvedTheme, ThemeMode, ThemePreset, contrast_ratio, export_toml,
    import_toml,
};

#[test]
fn preset_ansi_palettes_meet_contrast_and_terminal_colors_are_real() {
    for preset in ThemePreset::ALL {
        let theme = ResolvedTheme::resolve(&ThemeConfig {
            preset,
            ..ThemeConfig::default()
        });
        for (index, color) in theme.ansi.iter().enumerate() {
            let ratio = contrast_ratio(*color, theme.background);
            assert!(
                ratio >= 3.0,
                "{} ansi[{index}] contrast {ratio:.2}",
                preset.as_str()
            );
        }
        let colors = theme.terminal_colors();
        assert!(colors.ansi.iter().all(Option::is_some));
        assert_eq!(colors.foreground, Some(theme.foreground));
    }
}

#[test]
fn ansi_and_mode_overrides_resolve_and_roundtrip_toml() {
    let mut config = ThemeConfig {
        mode: Some(ThemeMode::Auto),
        light_preset: ThemePreset::Paper,
        dark_preset: ThemePreset::Berlin,
        ..ThemeConfig::default()
    };
    config.set_ansi(1, "#112233").expect("ansi");
    let light = ResolvedTheme::resolve_with_appearance(&config, SystemAppearance::Light);
    let dark = ResolvedTheme::resolve_with_appearance(&config, SystemAppearance::Dark);
    let unknown = ResolvedTheme::resolve_with_appearance(&config, SystemAppearance::Unknown);
    assert_eq!(light.preset_label(), "paper");
    assert_eq!(dark.preset_label(), "berlin");
    assert_eq!(unknown.preset_label(), "berlin");
    assert_eq!(dark.ansi[1], corvnox_types::Rgb8::new(0x11, 0x22, 0x33));
    assert_eq!(dark.terminal_colors().ansi[1], Some(dark.ansi[1]));

    let exported = export_toml(&config).expect("export");
    let imported = import_toml(&exported).expect("import");
    assert_eq!(imported, config);
    let mut bad = ThemeConfig::default();
    bad.set_ansi(0, "nothex").expect("set");
    assert!(export_toml(&bad).is_err());
    assert!(import_toml(&"x".repeat(MAX_THEME_TOML_BYTES + 1)).is_err());
}
