// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_types::Rgb8;

use crate::config::ThemeConfig;

use super::{ResolvedTheme, ThemePreset};

fn channel(value: u8) -> f64 {
    let c = f64::from(value) / 255.0;
    if c <= 0.039_28 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(rgb: Rgb8) -> f64 {
    0.2126 * channel(rgb.r) + 0.7152 * channel(rgb.g) + 0.0722 * channel(rgb.b)
}

fn contrast(a: Rgb8, b: Rgb8) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

#[test]
fn all_presets_meet_text_and_indicator_contrast() {
    for preset in ThemePreset::ALL {
        let theme = ResolvedTheme::resolve(&ThemeConfig {
            preset,
            ..ThemeConfig::default()
        });
        let text_pairs = [
            (theme.foreground, theme.background),
            (theme.ui_foreground, theme.ui_background),
            (theme.ui_foreground, theme.sidebar_bg),
            (theme.ui_foreground, theme.modal_bg),
            (theme.ui_foreground, theme.popup_bg),
            (theme.tab_active_fg, theme.tab_active_bg),
            (theme.tab_active_fg, theme.workspace_bar_bg),
            (theme.tab_inactive_fg, theme.workspace_bar_bg),
            (theme.tab_inactive_fg, theme.terminal_strip_bg),
            (theme.foreground, theme.pane_bg),
            (theme.selection_fg, theme.selection_bg),
        ];
        for (fg, bg) in text_pairs {
            assert!(
                contrast(fg, bg) >= 4.5,
                "{} text contrast {:.2}",
                preset.as_str(),
                contrast(fg, bg)
            );
        }
        let ind_pairs = [
            (theme.focus, theme.background),
            (theme.focus_ring, theme.background),
            (theme.focus, theme.sidebar_bg),
            (theme.focus_ring, theme.ui_background),
            (theme.indicator, theme.workspace_bar_bg),
            (theme.indicator, theme.terminal_strip_bg),
            (theme.workspace_dot, theme.workspace_bar_bg),
            (theme.accent, theme.sidebar_bg),
            (theme.accent, theme.ui_background),
            (theme.warning, theme.sidebar_bg),
            (theme.attention, theme.sidebar_bg),
            (theme.success, theme.sidebar_bg),
            (theme.progress, theme.sidebar_bg),
            (theme.danger, theme.sidebar_bg),
            (theme.divider_hover, theme.background),
            (theme.drop_target_border, theme.sidebar_bg),
        ];
        for (fg, bg) in ind_pairs {
            assert!(
                contrast(fg, bg) >= 3.0,
                "{} indicator contrast {:.2}",
                preset.as_str(),
                contrast(fg, bg)
            );
        }
    }
}
