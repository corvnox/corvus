// SPDX-License-Identifier: GPL-3.0-or-later

//! Display value strings for settings rows.

use crate::config::{
    CorvusConfig, CursorShape as TerminalShape, CursorStyle as TerminalStyle, Density as UiDensity,
};
use crate::i18n::{Language, LanguageSetting, keys, text};

use super::rows::SettingRow;

/// Localized display value for `row` under `cfg`.
#[must_use]
pub fn row_value(lang: Language, row: SettingRow, cfg: &CorvusConfig) -> String {
    use SettingRow::*;
    let onoff = |value: bool| {
        text(
            lang,
            if value {
                keys::settings::SETTINGS_ON
            } else {
                keys::settings::SETTINGS_OFF
            },
        )
        .to_owned()
    };
    match row {
        Language => match cfg.language {
            LanguageSetting::En => "en",
            LanguageSetting::Es => "es",
            LanguageSetting::Auto => "auto",
        }
        .to_owned(),
        Density => match cfg.ui.density {
            UiDensity::Comfortable => "comfortable",
            UiDensity::Compact => "compact",
        }
        .to_owned(),
        TabBarHeight => cfg.ui.tab_bar_height.to_string(),
        TerminalTabHeight => cfg.ui.terminal_tab_height.to_string(),
        SidebarWidth => cfg.ui.sidebar_width.to_string(),
        BorderWidth => cfg.ui.border_width.to_string(),
        DividerWidth => cfg.ui.divider_width.to_string(),
        FontSize => format!("{:.1}", cfg.font.size),
        FontFamily => cfg
            .font
            .family
            .clone()
            .unwrap_or_else(|| text(lang, keys::settings::SETTINGS_SYSTEM).to_owned()),
        FontPadding => cfg.font.padding.to_string(),
        CursorStyle => match cfg.cursor.style {
            TerminalStyle::Compress => "compress",
            TerminalStyle::Blink => "blink",
            TerminalStyle::Steady => "steady",
            TerminalStyle::Expand => "expand",
        }
        .to_owned(),
        CursorShape => match cfg.cursor.shape {
            TerminalShape::Block => "block",
            TerminalShape::Bar => "bar",
            TerminalShape::Underline => "underline",
        }
        .to_owned(),
        CursorBlink => onoff(cfg.cursor.blink),
        CursorPeriod => cfg.cursor.blink_period_ms.to_string(),
        ReducedRespect => onoff(cfg.motion.respect_reduced_motion),
        ReducedFlag => onoff(cfg.motion.reduced),
        RestoreEnabled => onoff(cfg.restore.enabled),
        MaxPanes => cfg.layout.max_panes.to_string(),
        MinPanePx => cfg.layout.min_pane_px.to_string(),
        DividerHit => cfg.layout.divider_hit_px.to_string(),
        SshEnabled => onoff(cfg.ssh.enabled),
        SshConfirm => onoff(cfg.ssh.require_confirmation),
        SshHide => onoff(cfg.ssh.hide_when_unavailable),
        FilesHidden => onoff(cfg.files.show_hidden),
        ThemeHighContrast => onoff(cfg.theme.high_contrast),
        ThemeOpen => String::new(),
    }
}
