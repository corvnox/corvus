// SPDX-License-Identifier: GPL-3.0-or-later

//! Setting row identifiers, groups, labels and filtered row lists.

use crate::i18n::keys::settings as k;
/// One general settings row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingRow {
    Language,
    Density,
    TabBarHeight,
    TerminalTabHeight,
    SidebarWidth,
    BorderWidth,
    DividerWidth,
    FontSize,
    FontFamily,
    FontPadding,
    CursorStyle,
    CursorShape,
    CursorBlink,
    CursorPeriod,
    ReducedRespect,
    ReducedFlag,
    RestoreEnabled,
    MaxPanes,
    MinPanePx,
    DividerHit,
    SshEnabled,
    SshConfirm,
    SshHide,
    FilesHidden,
    ThemeHighContrast,
    ThemeOpen,
}
/// Every general row in display order.
pub const GENERAL_ROWS: [SettingRow; 26] = [
    SettingRow::Language,
    SettingRow::Density,
    SettingRow::TabBarHeight,
    SettingRow::TerminalTabHeight,
    SettingRow::SidebarWidth,
    SettingRow::BorderWidth,
    SettingRow::DividerWidth,
    SettingRow::FontSize,
    SettingRow::FontFamily,
    SettingRow::FontPadding,
    SettingRow::CursorStyle,
    SettingRow::CursorShape,
    SettingRow::CursorBlink,
    SettingRow::CursorPeriod,
    SettingRow::ReducedRespect,
    SettingRow::ReducedFlag,
    SettingRow::RestoreEnabled,
    SettingRow::MaxPanes,
    SettingRow::MinPanePx,
    SettingRow::DividerHit,
    SettingRow::SshEnabled,
    SettingRow::SshConfirm,
    SettingRow::SshHide,
    SettingRow::FilesHidden,
    SettingRow::ThemeHighContrast,
    SettingRow::ThemeOpen,
];

impl SettingRow {
    /// Localized label key for this row.
    #[must_use]
    pub const fn label_key(self) -> &'static str {
        use SettingRow::*;
        match self {
            Language => k::SETTINGS_LANGUAGE,
            Density => k::SETTINGS_DENSITY,
            TabBarHeight => k::SETTINGS_TAB_BAR_HEIGHT,
            TerminalTabHeight => k::SETTINGS_TERMINAL_TAB_HEIGHT,
            SidebarWidth => k::SETTINGS_SIDEBAR_WIDTH,
            BorderWidth => k::SETTINGS_BORDER_WIDTH,
            DividerWidth => k::SETTINGS_DIVIDER_WIDTH,
            FontSize => k::SETTINGS_FONT_SIZE,
            FontFamily => k::SETTINGS_FONT_FAMILY,
            FontPadding => k::SETTINGS_FONT_PADDING,
            CursorStyle => k::SETTINGS_CURSOR_STYLE,
            CursorShape => k::SETTINGS_CURSOR_SHAPE,
            CursorBlink => k::SETTINGS_CURSOR_BLINK,
            CursorPeriod => k::SETTINGS_CURSOR_PERIOD,
            ReducedRespect => k::SETTINGS_REDUCED_RESPECT,
            ReducedFlag => k::SETTINGS_REDUCED,
            RestoreEnabled => k::SETTINGS_RESTORE,
            MaxPanes => k::SETTINGS_MAX_PANES,
            MinPanePx => k::SETTINGS_MIN_PANE,
            DividerHit => k::SETTINGS_DIVIDER_HIT,
            SshEnabled => k::SETTINGS_SSH_ENABLED,
            SshConfirm => k::SETTINGS_SSH_CONFIRM,
            SshHide => k::SETTINGS_SSH_HIDE,
            FilesHidden => k::SETTINGS_FILES_HIDDEN,
            ThemeHighContrast => k::SETTINGS_THEME_HIGH_CONTRAST,
            ThemeOpen => k::SETTINGS_THEME_OPEN,
        }
    }
}
