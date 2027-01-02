// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal dialog paint view variants.

use super::dialog::{ConfirmView, PromptView};
use crate::ssh::SshProfileView;
use crate::theme::ThemePreset;
/// Modal view variants.
pub enum ModalView {
    /// SSH manager list/form/confirm.
    Ssh(SshView),
    /// Theme panel.
    Theme(ThemeView),
    /// Confirmation dialog.
    Confirm(ConfirmView),
    /// Single-line prompt dialog.
    Prompt(PromptView),
}

/// SSH manager paint data.
pub struct SshView {
    /// Loaded profile views.
    pub profiles: Vec<SshProfileView>,
    /// Selected list index.
    pub selected: Option<usize>,
    /// Edit form when editing.
    pub edit: Option<SshEditView>,
    /// Connect confirmation when present.
    pub confirm: Option<SshConfirmView>,
    /// Sanitized error message.
    pub error: Option<String>,
    /// Sanitized diagnostics.
    pub diagnostics: Vec<String>,
    /// Helper display label.
    pub helper: Option<String>,
}

/// SSH edit form display state.
pub struct SshEditView {
    /// Profile name (file stem).
    pub name: String,
    /// Label/value field pairs.
    pub fields: Vec<(String, String)>,
    /// Focused field index.
    pub focus: usize,
    /// Whether this is a new profile.
    pub is_new: bool,
}

/// SSH connect confirmation display state.
pub struct SshConfirmView {
    /// Profile name.
    pub name: String,
    /// Destination summary.
    pub destination: String,
    /// Strict argv preview line.
    pub preview: String,
}

/// Theme panel paint data.
pub struct ThemeView {
    /// Presets with selected flags.
    pub presets: Vec<(ThemePreset, bool)>,
    /// Selected preset.
    pub selected: ThemePreset,
    /// Localized token group titles.
    pub groups: Vec<&'static str>,
    /// Token label/value pairs.
    pub tokens: Vec<(String, String)>,
    /// Numeric control label/value pairs.
    pub numeric: Vec<(String, String)>,
    /// Collapsed group flags.
    pub collapsed: Vec<bool>,
    /// Focused token index.
    pub focus: Option<usize>,
    /// Focused numeric index.
    pub numeric_focus: Option<usize>,
    /// Scroll offset in logical pixels.
    pub scroll: i32,
    /// Inline contrast status lines (label, ratio, ok).
    pub contrast: Vec<(String, String, bool)>,
    /// ANSI color label/value pairs.
    pub ansi: Vec<(String, String)>,
    /// Theme option label/value pairs.
    pub options: Vec<(String, String)>,
    /// Focused ANSI color index (0..16).
    pub ansi_focus: Option<usize>,
    /// Focused option index.
    pub option_focus: Option<usize>,
    /// ANSI section heading.
    pub ansi_title: String,
    /// Options section heading.
    pub options_title: String,
    /// Candidate hex colors for the visual selector.
    pub palette_colors: Vec<String>,
    /// Whether a token/ANSI field is focused for color picking.
    pub palette_focus: bool,
    /// Sanitized error message.
    pub error: Option<String>,
}
