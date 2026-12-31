// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn defaults_validate_and_roundtrip_toml() {
    let config = CorvusConfig::default();
    assert!(config.validate().is_ok());
    let text = toml::to_string_pretty(&config).expect("serialize");
    let parsed = parse(&text).expect("parse");
    assert_eq!(parsed, config);
    assert_eq!(config.theme.preset, crate::theme::ThemePreset::Berlin);
    assert!(config.ssh.require_confirmation);
    assert_eq!(config.cursor.style, CursorStyle::Compress);
}

#[test]
fn invalid_values_and_unknown_fields_are_rejected() {
    assert!(parse("[cursor]\nblink_period_ms = 50\n").is_err());
    assert!(parse("[ui]\nsidebar_width = 10\n").is_err());
    assert!(parse("[theme]\nborder = \"red\"\n").is_err());
    assert!(parse("[theme]\nopacity = 0.1\n").is_err());
    assert!(parse("[layout]\nmax_panes = 0\n").is_err());
    assert!(parse("unknown_key = 1\n").is_err());
    assert!(parse("[ssh]\nhelper = \"a b\"\n").is_err());
    assert!(parse("schema = 99\n").is_err());
    assert!(parse("[theme]\ndivider_visual_width = 0\n").is_err());
    assert!(parse("[theme]\ndivider_radius = 9\n").is_err());
    assert!(parse("[theme]\nbackground_mode = \"neon\"\n").is_err());
    assert!(parse("[theme]\nsidebar_row_hover = \"nope\"\n").is_err());
    assert!(parse("[shortcuts]\nnew_tab = \"Ctrl+Nope\"\n").is_err());
    assert!(parse("[shortcuts]\nnew_tab = \"Ctrl+Shift+N\"\n").is_err());
    assert!(parse("[shortcuts]\nnew_tab = \"Ctrl+Alt+K\"\n").is_ok());
    assert!(parse("[[profiles]]\nname = \"x\"\nprogram = \"-bad\"\n").is_err());
}

#[test]
fn presets_apply_without_token_overrides_and_files_are_bounded() {
    let config = parse("[theme]\npreset = \"dracula\"\n").expect("dracula");
    let resolved = crate::theme::ResolvedTheme::resolve(&config.theme);
    assert_eq!(resolved.border, corvnox_types::Rgb8::new(0x44, 0x47, 0x5a));
    let dir = std::env::temp_dir().join(format!("corvus-cfg-{}", std::process::id()));
    let path = dir.join("config.toml");
    save_atomic(&path, &config).expect("save");
    assert_eq!(load(&path).expect("load"), config);
    let big = "x".repeat(MAX_CONFIG_BYTES + 10);
    assert!(parse(&big).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}
