// SPDX-License-Identifier: GPL-3.0-or-later

//! Setting row sections, labels and general filtered lists.

use crate::i18n::{Language, keys::settings as k, text};

use super::rows::{GENERAL_ROWS, SettingRow};

impl SettingRow {
    /// Localized section key for this row.
    #[must_use]
    pub const fn section_key(self) -> &'static str {
        use SettingRow::*;
        match self {
            Language | Density | TabBarHeight | TerminalTabHeight | SidebarWidth | BorderWidth
            | DividerWidth => k::SETTINGS_GROUP_UI,
            FontSize | FontFamily | FontPadding => k::SETTINGS_GROUP_FONT,
            CursorStyle | CursorShape | CursorBlink | CursorPeriod => k::SETTINGS_GROUP_CURSOR,
            ReducedRespect | ReducedFlag => k::SETTINGS_GROUP_MOTION,
            RestoreEnabled => k::SETTINGS_GROUP_RESTORE,
            MaxPanes | MinPanePx | DividerHit => k::SETTINGS_GROUP_LAYOUT,
            SshEnabled | SshConfirm | SshHide => k::SETTINGS_GROUP_SSH,
            FilesHidden => k::SETTINGS_GROUP_FILES,
            ThemeHighContrast | ThemeOpen => k::SETTINGS_GROUP_THEME,
        }
    }

    /// Localized label text.
    #[must_use]
    pub fn label(self, lang: Language) -> &'static str {
        text(lang, self.label_key())
    }
}

/// General rows filtered by substring on label/section.
#[must_use]
pub fn filtered_general(lang: Language, filter: &str) -> Vec<SettingRow> {
    let needle = filter.trim().to_ascii_lowercase();
    GENERAL_ROWS
        .into_iter()
        .filter(|row| {
            needle.is_empty()
                || row.label(lang).to_ascii_lowercase().contains(&needle)
                || text(lang, row.section_key())
                    .to_ascii_lowercase()
                    .contains(&needle)
        })
        .collect()
}
