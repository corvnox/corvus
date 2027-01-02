// SPDX-License-Identifier: GPL-3.0-or-later

//! Root Corvus configuration document and schema version.

use serde::{Deserialize, Serialize};

use crate::i18n::LanguageSetting;
use crate::model::profile::ShellProfile;

use super::features::{
    CursorConfig, FilesConfig, MotionConfig, ProfileConfig, ShortcutsConfig, SshConfig,
};
use super::theme::ThemeConfig;
use super::ui::{FontConfig, LayoutConfig, RestoreConfig, UiConfig};

/// Current Corvus config schema version.
pub const CONFIG_SCHEMA: u32 = 1;

/// Complete Corvus configuration (separate from persisted state).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CorvusConfig {
    /// Schema version; must equal [`CONFIG_SCHEMA`].
    pub schema: u32,
    /// UI language (`en` default, `es`, or `auto`).
    pub language: LanguageSetting,
    /// Window chrome geometry and sidebar options.
    pub ui: UiConfig,
    /// Terminal font and padding options.
    pub font: FontConfig,
    /// Corvus chrome colors and opacity.
    pub theme: ThemeConfig,
    /// Split layout limits.
    pub layout: LayoutConfig,
    /// State restore preference.
    pub restore: RestoreConfig,
    /// SSH helper and confirmation preferences.
    pub ssh: SshConfig,
    /// Cursor blink style shared with terminal rendering.
    pub cursor: CursorConfig,
    /// Reduced-motion behavior.
    pub motion: MotionConfig,
    /// Configurable shortcut chords.
    pub shortcuts: ShortcutsConfig,
    /// File tree, preview and workspace indexing limits.
    pub files: FilesConfig,
    /// Local shell/profile launchers.
    #[serde(default)]
    pub profiles: Vec<ProfileConfig>,
}

impl Default for CorvusConfig {
    fn default() -> Self {
        Self {
            schema: CONFIG_SCHEMA,
            language: LanguageSetting::En,
            ui: UiConfig::default(),
            font: FontConfig::default(),
            theme: ThemeConfig::default(),
            layout: LayoutConfig::default(),
            restore: RestoreConfig::default(),
            ssh: SshConfig::default(),
            cursor: CursorConfig::default(),
            motion: MotionConfig::default(),
            shortcuts: ShortcutsConfig::default(),
            files: FilesConfig::default(),
            profiles: Vec::new(),
        }
    }
}

impl CorvusConfig {
    /// Converts configured local profile entries into validated profiles.
    #[must_use]
    pub fn shell_profiles(&self) -> Vec<ShellProfile> {
        self.profiles
            .iter()
            .filter_map(|entry| {
                let cwd = entry.cwd.as_ref().map(std::path::PathBuf::from);
                ShellProfile::new(&entry.name, &entry.program, entry.args.clone(), cwd)
            })
            .collect()
    }
}
