// SPDX-License-Identifier: GPL-3.0-or-later

//! Applying step adjustments and inline text edits to a working config.

use crate::config::{
    CorvusConfig, CursorShape as TerminalShape, CursorStyle as TerminalStyle, Density as UiDensity,
};
use crate::i18n::LanguageSetting;

use super::adjust_text::step_u32;
use super::rows::SettingRow;

/// Adjusts `row` in `cfg` by `delta`, clamping to valid ranges and validating.
pub fn adjust_row(cfg: &mut CorvusConfig, row: SettingRow, delta: i32) -> Result<(), String> {
    if delta == 0 {
        return Ok(());
    }
    let forward = delta > 0;
    use SettingRow::*;
    match row {
        Language => {
            cfg.language = match (cfg.language, forward) {
                (LanguageSetting::En, true) => LanguageSetting::Es,
                (LanguageSetting::En, false) => LanguageSetting::Auto,
                (LanguageSetting::Es, true) => LanguageSetting::Auto,
                (LanguageSetting::Es, false) => LanguageSetting::En,
                (LanguageSetting::Auto, true) => LanguageSetting::En,
                (LanguageSetting::Auto, false) => LanguageSetting::Es,
            };
        }
        Density => {
            cfg.ui.density = match (cfg.ui.density, forward) {
                (UiDensity::Comfortable, true) => UiDensity::Compact,
                (UiDensity::Comfortable, false) => UiDensity::Compact,
                (UiDensity::Compact, true) => UiDensity::Comfortable,
                (UiDensity::Compact, false) => UiDensity::Comfortable,
            };
        }
        TabBarHeight => step_u32(&mut cfg.ui.tab_bar_height, delta, 2, 28, 72),
        TerminalTabHeight => step_u32(&mut cfg.ui.terminal_tab_height, delta, 2, 24, 64),
        SidebarWidth => step_u32(&mut cfg.ui.sidebar_width, delta, 8, 160, 480),
        BorderWidth => step_u32(&mut cfg.ui.border_width, delta, 1, 0, 12),
        DividerWidth => step_u32(&mut cfg.ui.divider_width, delta, 1, 2, 16),
        FontSize => {
            cfg.font.size = (cfg.font.size + delta as f32 * 0.5).clamp(6.0, 32.0);
        }
        FontPadding => step_u32(&mut cfg.font.padding, delta, 1, 0, 16),
        CursorStyle => {
            cfg.cursor.style = match (cfg.cursor.style, forward) {
                (TerminalStyle::Compress, true) => TerminalStyle::Blink,
                (TerminalStyle::Compress, false) => TerminalStyle::Expand,
                (TerminalStyle::Blink, true) => TerminalStyle::Steady,
                (TerminalStyle::Blink, false) => TerminalStyle::Compress,
                (TerminalStyle::Steady, true) => TerminalStyle::Expand,
                (TerminalStyle::Steady, false) => TerminalStyle::Blink,
                (TerminalStyle::Expand, true) => TerminalStyle::Compress,
                (TerminalStyle::Expand, false) => TerminalStyle::Steady,
            };
        }
        CursorShape => {
            cfg.cursor.shape = match (cfg.cursor.shape, forward) {
                (TerminalShape::Block, true) => TerminalShape::Bar,
                (TerminalShape::Block, false) => TerminalShape::Underline,
                (TerminalShape::Bar, true) => TerminalShape::Underline,
                (TerminalShape::Bar, false) => TerminalShape::Block,
                (TerminalShape::Underline, true) => TerminalShape::Block,
                (TerminalShape::Underline, false) => TerminalShape::Bar,
            };
        }
        CursorBlink => cfg.cursor.blink = !cfg.cursor.blink,
        CursorPeriod => step_u32(&mut cfg.cursor.blink_period_ms, delta, 100, 200, 5000),
        ReducedRespect => cfg.motion.respect_reduced_motion = !cfg.motion.respect_reduced_motion,
        ReducedFlag => cfg.motion.reduced = !cfg.motion.reduced,
        RestoreEnabled => cfg.restore.enabled = !cfg.restore.enabled,
        MaxPanes => {
            let max = crate::model::workspace::MAX_PANES as u32;
            let mut value = cfg.layout.max_panes as u32;
            step_u32(&mut value, delta, 1, 1, max);
            cfg.layout.max_panes = value as usize;
        }
        MinPanePx => step_u32(&mut cfg.layout.min_pane_px, delta, 10, 40, 400),
        DividerHit => {
            let value = (cfg.layout.divider_hit_px + delta).clamp(2, 16);
            cfg.layout.divider_hit_px = value;
        }
        SshEnabled => cfg.ssh.enabled = !cfg.ssh.enabled,
        SshConfirm => cfg.ssh.require_confirmation = !cfg.ssh.require_confirmation,
        SshHide => cfg.ssh.hide_when_unavailable = !cfg.ssh.hide_when_unavailable,
        FilesHidden => cfg.files.show_hidden = !cfg.files.show_hidden,
        ThemeHighContrast => cfg.theme.high_contrast = !cfg.theme.high_contrast,
        FontFamily | ThemeOpen => {}
    }
    cfg.validate().map_err(|error| error.to_string())
}
